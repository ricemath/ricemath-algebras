//! Native replay of every fixture row through the numbered `call` of the WebAssembly crate.
//!
//! Stdout: one `R` line per row (tab separated: `R`, type, function number, function, case,
//! arguments, results, status, detail field), then `END <count>`. Numbers are 16 hex digits of
//! `to_bits`, with `,` between them (`-` for none). The Node replay calls the module with the same
//! arguments and compares the lines. Pass `--c-api` for the separate C-compatible stream. Native f64 outcomes include `BadCall`; typed fixture
//! error columns are checked by the existing native fixture tests. Invalid rows fail the run.
use core::fmt::Write as _;
use std::io::Write as _;

use ricemath_algebras::{Error, Signature, cd, division, exp_log, matrix};
use ricemath_algebras_capi as capi;
use ricemath_algebras_wasm::{FUNCTION_NAMES, Fault, OCTONION_NAMES, call, call_octonion};

#[path = "part_three/calls.rs"]
mod calls;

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

/// C-compatible slice calls bypass the wasm wire validation and use C argument positions.
/// Fixed-size calls already use the same core functions; only their positions need remapping.
fn c_result(
    function: u32,
    sig: &str,
    args: &str,
    slots: &[f64],
    out: &mut Vec<f64>,
) -> Result<(i32, String), String> {
    let params: &[&[&str]] = match function {
        0 => &[&["gammas"], &[], &["i"], &["j"]],
        8..=10 => &[&["sig", "gammas"], &[], &["x"], &[], &["y"], &[], &["z"]],
        12..=27 => &[&["x"], &[], &["p"]],
        30 => &[&["sig", "gammas"], &[], &["a"], &[], &["p"]],
        37 => &[&["u"], &["v"]],
        45..=50 => &[&["z", "p"]],
        51..=52 | 54 => &[&["q", "m"]],
        53 => &[&["rho"], &["phi"]],
        _ => &[&["sig", "gammas"], &[], &["a"], &[], &["b"], &[], &["c"]],
    };
    let result = if matches!(function, 1..=11 | 28..=36 | 39) {
        let gammas = sig
            .split_once(':')
            .map_or("", |(_, g)| g)
            .split(',')
            .filter(|g| !g.is_empty())
            .map(|g| g.parse::<i8>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let values = args
            .split('|')
            .map(numbers)
            .collect::<Result<Vec<_>, _>>()?;
        c_slice(function, &gammas, &values, out).map_err(|e| capi::fault_of(&e, params))
    } else {
        match call(function, slots, out) {
            Ok(()) => Ok(()),
            Err(Fault::Core(fault)) => {
                let d = fault.detail();
                let field = detail_text(&d.field);
                let mut code = d.code;
                if code & 255 == 1 {
                    code = 1 + params
                        .iter()
                        .position(|names| names.contains(&field.as_str()))
                        .map_or(0, |n| i32::try_from(n + 1).unwrap_or(0) * 256);
                }
                return Ok((code, if field.is_empty() { "-".into() } else { field }));
            }
            Err(Fault::BadCall(reason)) => return Err(reason.into()),
        }
    };
    match result {
        Ok(()) => Ok((0, "-".into())),
        Err(fault) => {
            out.clear();
            let d = fault.detail();
            let field = detail_text(&d.field);
            Ok((d.code, if field.is_empty() { "-".into() } else { field }))
        }
    }
}

fn detail_text(bytes: &[core::ffi::c_char]) -> String {
    bytes
        .iter()
        .map(|c| char::from(c.to_ne_bytes().first().copied().unwrap_or(0)))
        .take_while(|&c| c != '\0')
        .collect()
}

/// Replay slice inputs through the core without imposing the wire layer's length checks.
fn c_slice(
    function: u32,
    gammas: &[i8],
    args: &[Vec<f64>],
    out: &mut Vec<f64>,
) -> Result<(), Error> {
    let sig = Signature::new(gammas)?;
    let a = args.first().map_or(&[][..], Vec::as_slice);
    let b = args.get(1).map_or(&[][..], Vec::as_slice);
    let c = args.get(2).map_or(&[][..], Vec::as_slice);
    out.resize(
        if matches!(function, 35 | 36) {
            sig.dim() * sig.dim()
        } else {
            sig.dim()
        },
        0.0,
    );
    match function {
        1 => cd::mul(&sig, a, b, out),
        2 => cd::conj(&sig, a, out),
        3 => division::inverse(&sig, a, out),
        4 => division::div_right(&sig, a, b, out),
        5 => division::div_left(&sig, a, b, out),
        6 => division::commutator(&sig, a, b, out),
        7 => division::associator(&sig, a, b, c, out),
        8 => division::moufang_left(&sig, a, b, c, out),
        9 => division::moufang_right(&sig, a, b, c, out),
        10 => division::moufang_middle(&sig, a, b, c, out),
        11 => cd::norm(&sig, a).map(|v| {
            out.clear();
            out.push(v);
        }),
        28 => exp_log::exp(&sig, a, out),
        29 => exp_log::ln(&sig, a, out),
        30 => exp_log::powf(&sig, a, b.first().copied().unwrap_or(f64::NAN), out),
        31 => exp_log::sin(&sig, a, out),
        32 => exp_log::cos(&sig, a, out),
        33 => exp_log::sinh(&sig, a, out),
        34 => exp_log::cosh(&sig, a, out),
        35 => matrix::left_mul_matrix(&sig, a, out),
        36 => matrix::right_mul_matrix(&sig, a, out),
        39 => matrix::is_zero_divisor_pair(&sig, a, b).map(|v| {
            out.clear();
            out.push(f64::from(v));
        }),
        _ => Err(Error::NoValue {
            reason: "unknown slice function",
        }),
    }
}

/// One row: the `R` line, or a failure text.
fn row(kind: &str, line: &str, c_api: bool) -> Result<String, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let (&name, &case, &sig, &args, &_error) = (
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
    let (status, field) = if c_api {
        c_result(function, sig, args, &slots, &mut out)?
    } else {
        match call(function, &slots, &mut out) {
            Ok(()) => (0, "-".to_string()),
            Err(Fault::BadCall(_)) => (100, "-".to_string()),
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
        }
    };
    Ok(format!(
        "R\t{kind}\t{function}\t{name}\t{case}\t{}\t{}\t{status}\t{field}",
        hex(&slots),
        hex(&out)
    ))
}

/// Status code and detail field of one octonion call; the results go into `out`.
fn octonion_status(
    function: usize,
    slots: &[f64],
    out: &mut Vec<f64>,
) -> Result<(i32, String), String> {
    let id = u32::try_from(function).map_err(|e| e.to_string())?;
    Ok(match call_octonion(id, slots, out) {
        Ok(()) => (0, "-".to_string()),
        Err(Fault::BadCall(_)) => (100, "-".to_string()),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let field = detail_text(&d.field);
            (
                d.code,
                if field.is_empty() {
                    "-".to_string()
                } else {
                    field
                },
            )
        }
    })
}

/// The `O` lines of the octonion group: `O`, number, function, case, argument slots, result slots,
/// status, detail field. Pass `--octonion`; the rows come from `tests/fixtures/oct_wasm.tsv`.
fn octonion_rows() -> Result<(Vec<String>, usize), String> {
    let text = include_str!("../../tests/fixtures/oct_wasm.tsv");
    let mut lines = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (&name, &case, &args) = (
            f.first().ok_or("no function")?,
            f.get(1).ok_or("no case")?,
            f.get(2).ok_or("no args")?,
        );
        let full = format!("rm_algebras_{name}");
        let function = OCTONION_NAMES
            .iter()
            .position(|n| n.to_bytes() == full.as_bytes())
            .ok_or(format!("{name} {case}: unknown function"))?;
        let slots: Vec<f64> = if args == "-" {
            Vec::new()
        } else {
            args.split(',').map(number).collect::<Result<_, _>>()?
        };
        let mut out = Vec::new();
        let (status, field) = octonion_status(function, &slots, &mut out)?;
        lines.push(format!(
            "O\t{function}\t{name}\t{case}\t{}\t{}\t{status}\t{field}",
            hex(&slots),
            hex(&out)
        ));
    }
    let count = lines.len();
    Ok((lines, count))
}

/// The `--octonion` run: print the `O` lines, then `END <count>`.
fn run_octonion() -> std::process::ExitCode {
    match octonion_rows() {
        Ok((lines, count)) => {
            let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
            for l in lines {
                let _ = writeln!(stdout, "{l}");
            }
            let _ = writeln!(stdout, "END {count}");
            let _ = stdout.flush();
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn main() -> std::process::ExitCode {
    if std::env::args().any(|arg| arg == "--octonion") {
        return run_octonion();
    }
    let c_api = std::env::args().any(|arg| arg == "--c-api");
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    let mut count = 0_usize;
    let mut failures = 0_usize;
    if std::env::args().any(|arg| arg == "--part-three") {
        // Only the calls of numbers 55 and up: the Node replay reads this stream after the fixtures.
        for (name, case, slots) in calls::part_three_calls() {
            let Some(function) = function_number(name) else {
                failures += 1;
                let _ = writeln!(std::io::stderr(), "part three {name}: unknown function");
                continue;
            };
            let mut out = Vec::new();
            let (status, field) = match call(function, &slots, &mut out) {
                Ok(()) => (0, "-".to_string()),
                Err(Fault::BadCall(_)) => (100, "-".to_string()),
                Err(Fault::Core(fault)) => {
                    let d = fault.detail();
                    let field = detail_text(&d.field);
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
            let _ = writeln!(
                stdout,
                "R\tpart_three\t{function}\t{name}\t{case}\t{}\t{}\t{status}\t{field}",
                hex(&slots),
                hex(&out)
            );
            count += 1;
        }
    }
    for (kind, text) in if std::env::args().any(|arg| arg == "--part-three") {
        &FILES[..0]
    } else {
        &FILES[..]
    } {
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        {
            match row(kind, line, c_api) {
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
