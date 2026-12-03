//! Native replay of every fixture row through the numbered `call` of the WebAssembly crate.
//!
//! Stdout: one `R` line per row (tab separated: `R`, type, function number, function, case,
//! arguments, results, status, detail field), then `END <count>`. Numbers are 16 hex digits of
//! `to_bits`, with `,` between them (`-` for none). The Node replay calls the module with the same
//! arguments and compares the lines. A `BadCall` or a status that differs from the `error`
//! column goes to stderr and the exit code is 1.
use std::fmt::Write as _;
use std::io::Write as _;

use ricemath_algebras_wasm::{FUNCTION_NAMES, Fault, call};

const FILES: [(&str, &str); 11] = [
    ("exact", include_str!("../../tests/fixtures/exact.tsv")),
    ("values", include_str!("../../tests/fixtures/values.tsv")),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    ),
    (
        "dual_inverse",
        include_str!("../../tests/data/dual_inverse.tsv"),
    ),
    (
        "dual_inverse_f32",
        include_str!("../../tests/data/dual_inverse_f32.tsv"),
    ),
    (
        "element_trig",
        include_str!("../../tests/data/element_trig.tsv"),
    ),
    (
        "element_trig_f32",
        include_str!("../../tests/data/element_trig_f32.tsv"),
    ),
    ("moufang", include_str!("../../tests/data/moufang.tsv")),
    (
        "split_functions",
        include_str!("../../tests/data/split_functions.tsv"),
    ),
    (
        "split_functions_f32",
        include_str!("../../tests/data/split_functions_f32.tsv"),
    ),
    (
        "zero_divisors",
        include_str!("../../tests/data/zero_divisors.tsv"),
    ),
];

fn number(field: &str) -> Result<f64, String> {
    field
        .parse()
        .map_err(|e| format!("bad number {field:?}: {e}"))
}

fn numbers(field: &str) -> Result<Vec<f64>, String> {
    if field == "-" {
        return Ok(Vec::new());
    }
    field.split(';').map(number).collect()
}

/// The function number of a fixture function name.
fn function_number(name: &str) -> Option<u32> {
    ["", "cd_", "division_"].iter().find_map(|prefix| {
        let full = format!("rm_algebras_{prefix}{name}");
        let at = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == full.as_bytes())?;
        u32::try_from(at).ok()
    })
}

/// The wire slots of a row: signature (when the function has one), then the arguments; every
/// argument but the last has a length slot in the functions with lists.
fn wire(function: u32, sig: &str, args: &str) -> Result<Vec<f64>, String> {
    let mut slots = Vec::new();
    if !matches!(function, 12..=27 | 37 | 45..=54) {
        let gammas = match sig.split_once(':') {
            Some((_, g)) => g
                .split(',')
                .filter(|v| !v.is_empty())
                .map(number)
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        slots.push(f64::from(
            u32::try_from(gammas.len()).map_err(|e| e.to_string())?,
        ));
        slots.extend(gammas);
    }
    if function == 38 {
        slots.push(4.0);
        return Ok(slots);
    }
    let list: Vec<&str> = if args == "-" {
        Vec::new()
    } else {
        args.split('|').collect()
    };
    let prefixed = matches!(function, 1 | 4..=10 | 30 | 39);
    for (i, arg) in list.iter().enumerate() {
        let values = numbers(arg)?;
        if prefixed && i + 1 < list.len() {
            slots.push(f64::from(
                u32::try_from(values.len()).map_err(|e| e.to_string())?,
            ));
        }
        slots.extend(values);
    }
    Ok(slots)
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let mut text = String::new();
    for (i, v) in values.iter().enumerate() {
        let _ = write!(
            text,
            "{}{:016x}",
            if i == 0 { "" } else { "," },
            v.to_bits()
        );
    }
    text
}

/// One row: the `R` line, or a failure text.
fn row(kind: &str, line: &str) -> Result<String, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let (&name, &case, &sig, &args, &error) = (
        f.first().ok_or("no function")?,
        f.get(1).ok_or("no case")?,
        f.get(2).ok_or("no sig")?,
        f.get(3).ok_or("no args")?,
        f.get(4).ok_or("no error")?,
    );
    let at = format!("{kind} {name} {case}");
    let function = function_number(name).ok_or(format!("{at}: unknown function"))?;
    let slots = wire(function, sig, args).map_err(|e| format!("{at}: {e}"))?;
    let mut out = Vec::new();
    let (status, field) = match call(function, &slots, &mut out) {
        Ok(()) => (0, "-".to_string()),
        Err(Fault::BadCall(reason)) => return Err(format!("{at}: BadCall: {reason}")),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let bytes: Vec<u8> = d
                .field
                .iter()
                .map(|c| c.to_ne_bytes().first().copied().unwrap_or(0))
                .take_while(|&b| b != 0)
                .collect();
            let field = String::from_utf8_lossy(&bytes).into_owned();
            (
                d.code,
                if field.is_empty() {
                    "-".to_string()
                } else {
                    field
                },
            )
        }
    };
    let want = match (error, status) {
        ("-", 0) => true,
        ("NoValue", 2) => true,
        (e, 1) => e.strip_prefix("InvalidInput:") == Some(field.as_str()),
        _ => false,
    };
    if !want {
        return Err(format!(
            "{at}: error column {error}, status {status} field {field}"
        ));
    }
    Ok(format!(
        "R\t{kind}\t{function}\t{name}\t{case}\t{}\t{}\t{status}\t{field}",
        hex(&slots),
        hex(&out)
    ))
}

fn main() -> std::process::ExitCode {
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    let mut count = 0_usize;
    let mut failures = 0_usize;
    for (kind, text) in FILES {
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        {
            match row(kind, line) {
                Ok(r) => {
                    let _ = writeln!(stdout, "{r}");
                    count += 1;
                }
                Err(e) => {
                    failures += 1;
                    let _ = writeln!(std::io::stderr(), "{e}");
                }
            }
        }
    }
    let _ = writeln!(stdout, "END {count}");
    let _ = stdout.flush();
    if failures == 0 {
        std::process::ExitCode::SUCCESS
    } else {
        let _ = writeln!(std::io::stderr(), "{failures} failed rows");
        std::process::ExitCode::FAILURE
    }
}
