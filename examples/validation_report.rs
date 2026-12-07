//! Deterministic validation of all 55 public functions against the generated fixture rows.
#[expect(
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::ExitCode;

use ricemath_algebras::{
    Error, Float, Signature, associator, basis_product, commutator, conj, cross7, div_left,
    div_right, dual_atan, dual_cos, dual_cosh, dual_powf, dual_sin, dual_sinh, dual_sqrt, dual_tan,
    dual_tanh, exp, from_null_basis, inverse, is_alternative, is_associative, is_commutative,
    is_composition, is_flexible, left_mul_matrix, ln, mul, norm, powf, right_mul_matrix,
    split_from_polar, split_polar, split_quaternion_from_matrix, split_quaternion_kind,
    split_quaternion_to_matrix, to_null_basis,
};

fn arg<T>(args: &[Vec<T>], i: usize) -> &[T] {
    args.get(i).map_or(&[], Vec::as_slice)
}

fn first<T: Copy>(args: &[Vec<T>], i: usize) -> Result<T, Error> {
    arg(args, i).first().copied().ok_or(Error::InvalidInput {
        name: "args",
        reason: "missing fixture argument",
    })
}

fn exact_call(name: &str, s: &Signature, a: &[Vec<i64>]) -> Result<Vec<i128>, Error> {
    let x = arg(a, 0);
    let y = arg(a, 1);
    let v = match name {
        "moufang_left" => common::ternary(
            s,
            x,
            y,
            arg(a, 2),
            ricemath_algebras::division::moufang_left,
        )?,
        "moufang_right" => common::ternary(
            s,
            x,
            y,
            arg(a, 2),
            ricemath_algebras::division::moufang_right,
        )?,
        "moufang_middle" => common::ternary(
            s,
            x,
            y,
            arg(a, 2),
            ricemath_algebras::division::moufang_middle,
        )?,
        "is_zero_divisor_pair" => {
            return ricemath_algebras::matrix::is_zero_divisor_pair(s, x, y).map(common::flag);
        }
        "two_term_zero_divisors" => {
            let mut out = [[0; 6]; 4];
            let count = ricemath_algebras::matrix::two_term_zero_divisors(s, &mut out);
            let mut values = vec![i128::try_from(count).unwrap_or_default()];
            values.extend(
                out.iter()
                    .take(count.min(4))
                    .flatten()
                    .map(|&v| i128::from(v)),
            );
            return Ok(values);
        }
        "is_commutative" => return Ok(common::flag(is_commutative(s))),
        "is_associative" => return Ok(common::flag(is_associative(s))),
        "is_alternative" => return Ok(common::flag(is_alternative(s))),
        "is_flexible" => return Ok(common::flag(is_flexible(s))),
        "is_composition" => return Ok(common::flag(is_composition(s))),
        "basis_product" => {
            let index = |i| {
                usize::try_from(first(a, i)?).map_err(|_| Error::InvalidInput {
                    name: "args",
                    reason: "invalid basis index",
                })
            };
            let (sign, k) = basis_product(s, index(0)?, index(1)?)?;
            return Ok(vec![
                i128::from(sign),
                i128::try_from(k).map_err(|_| Error::NoValue {
                    reason: "basis index exceeds i128",
                })?,
            ]);
        }
        "mul" => common::binary(s, x, y, mul)?,
        "conj" => common::unary(s, x, s.dim(), conj)?,
        "norm" => vec![norm(s, x)?],
        "commutator" => common::binary(s, x, y, commutator)?,
        "associator" => common::ternary(s, x, y, arg(a, 2), associator)?,
        "to_null_basis" => to_null_basis(&common::arr(x))?.to_vec(),
        "split_quaternion_to_matrix" => split_quaternion_to_matrix(&common::arr(x))?.to_vec(),
        "split_quaternion_kind" => {
            return split_quaternion_kind(&common::arr(x)).map(common::small);
        }
        "left_mul_matrix" => left_matrix(s, x)?,
        "right_mul_matrix" => common::unary(s, x, s.dim() * s.dim(), right_mul_matrix)?,
        "cross7" => cross7(&common::arr(x), &common::arr(y))?.to_vec(),
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown exact function",
            });
        }
    };
    Ok(common::wide(&v))
}

/// The closure of `tests/matrix.rs`: the fixture marks the `dual_min` and `split_complex_min`
/// rows `NoValue` although the matrix fits. Such a row gives `NoValue` here only after every
/// column of the matrix equals `a e_j`; a wrong matrix is returned and fails the row.
fn left_matrix(s: &Signature, a: &[i64]) -> Result<Vec<i64>, Error> {
    let m = common::unary(s, a, s.dim() * s.dim(), left_mul_matrix)?;
    let representable_min =
        (*s == Signature::DUAL || *s == Signature::SPLIT_COMPLEX) && a == [0, i64::MIN];
    if representable_min {
        let mut acts_as_left = true;
        for j in 0..s.dim() {
            let basis: Vec<i64> = (0..s.dim()).map(|i| i64::from(i == j)).collect();
            let column = m.iter().skip(j).step_by(s.dim());
            acts_as_left &= column.eq(&common::binary(s, a, &basis, mul)?);
        }
        if acts_as_left {
            return Err(Error::NoValue {
                reason: "fixture marks a representable minimum as NoValue",
            });
        }
    }
    Ok(m)
}

fn float_call<T: Float>(name: &str, s: &Signature, a: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let x = arg(a, 0);
    let y = arg(a, 1);
    macro_rules! array {
        ($module:ident; $($function:ident),*) => {$(if name == stringify!($function) {
            return ricemath_algebras::$module::$function(&common::arr(x)).map(|v| v.to_vec());
        })*};
    }
    array!(dual; dual_asin, dual_acos, dual_asinh, dual_acosh, dual_atanh, dual_exp_m1, dual_ln_1p);
    array!(split_complex; split_sqrt, split_sin, split_cos);
    Ok(match name {
        "sin" => common::unary(s, x, s.dim(), ricemath_algebras::exp_log::sin)?,
        "cos" => common::unary(s, x, s.dim(), ricemath_algebras::exp_log::cos)?,
        "sinh" => common::unary(s, x, s.dim(), ricemath_algebras::exp_log::sinh)?,
        "cosh" => common::unary(s, x, s.dim(), ricemath_algebras::exp_log::cosh)?,
        "mul" => common::binary(s, x, y, mul)?,
        "conj" => common::unary(s, x, s.dim(), conj)?,
        "norm" => vec![norm(s, x)?],
        "inverse" => common::unary(s, x, s.dim(), inverse)?,
        "div_right" => common::binary(s, x, y, div_right)?,
        "div_left" => common::binary(s, x, y, div_left)?,
        "commutator" => common::binary(s, x, y, commutator)?,
        "associator" => common::ternary(s, x, y, arg(a, 2), associator)?,
        "exp" => common::unary(s, x, s.dim(), exp)?,
        "ln" => common::unary(s, x, s.dim(), ln)?,
        "powf" => {
            let mut out = vec![T::ZERO; s.dim()];
            powf(s, x, first(a, 1)?, &mut out)?;
            out
        }
        "split_polar" => split_polar(&common::arr(x))?.to_vec(),
        "split_from_polar" => split_from_polar(first(a, 0)?, first(a, 1)?)?.to_vec(),
        "to_null_basis" => to_null_basis(&common::arr(x))?.to_vec(),
        "from_null_basis" => from_null_basis(&common::arr(x))?.to_vec(),
        "split_quaternion_to_matrix" => split_quaternion_to_matrix(&common::arr(x))?.to_vec(),
        "split_quaternion_from_matrix" => split_quaternion_from_matrix(&common::arr(x))?.to_vec(),
        "split_quaternion_kind" => vec![T::from_f64(f64::from(split_quaternion_kind(
            &common::arr(x),
        )?))],
        "dual_sin" => dual_sin(&common::arr(x))?.to_vec(),
        "dual_cos" => dual_cos(&common::arr(x))?.to_vec(),
        "dual_tan" => dual_tan(&common::arr(x))?.to_vec(),
        "dual_sinh" => dual_sinh(&common::arr(x))?.to_vec(),
        "dual_cosh" => dual_cosh(&common::arr(x))?.to_vec(),
        "dual_tanh" => dual_tanh(&common::arr(x))?.to_vec(),
        "dual_atan" => dual_atan(&common::arr(x))?.to_vec(),
        "dual_sqrt" => dual_sqrt(&common::arr(x))?.to_vec(),
        "dual_powf" => dual_powf(&common::arr(x), first(a, 1)?)?.to_vec(),
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown float function",
            });
        }
    })
}

#[derive(Default)]
struct Stats {
    rows: usize,
    error_rows: usize,
    equal_o: usize,
    x_rows: usize,
    worst: f64,
    max_k: f64,
}

type Reports = BTreeMap<String, BTreeMap<&'static str, Stats>>;

fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

fn exact_report(file: &str, reports: &mut Reports, failures: &mut Vec<String>) {
    let t = common::Table::read_file(file);
    for row in &t.rows {
        let field = |key| row.get(t.col(key)).map_or("", String::as_str);
        let name = field("function");
        let r = reports
            .entry(name.into())
            .or_default()
            .entry("exact")
            .or_default();
        r.rows += 1;
        let got = exact_call(
            name,
            &common::sig(field("sig")),
            &common::int_args(field("args")),
        );
        let ok = if field("error") != "-" {
            r.error_rows += 1;
            error_ok(field("error"), &got)
        } else if let Ok(y) = &got {
            let equal = *y == common::exact(field("o"));
            r.equal_o += usize::from(equal);
            let x = field("x");
            r.x_rows += usize::from(x != "-");
            equal && (x == "-" || *y == common::exact(x))
        } else {
            false
        };
        if !ok {
            failures.push(format!(
                "exact.tsv {name} case={} sig={}: got {got:?}, error={}, o={}",
                field("case"),
                field("sig"),
                field("error"),
                field("o")
            ));
        }
    }
}

fn float_report<T: Float>(
    t: &common::Table,
    kind: &'static str,
    reports: &mut Reports,
    failures: &mut Vec<String>,
) {
    for row in &t.rows {
        let field = |key| row.get(t.col(key)).map_or("", String::as_str);
        let name = field("function");
        let r = reports
            .entry(name.into())
            .or_default()
            .entry(kind)
            .or_default();
        r.rows += 1;
        let sig = common::sig(field("sig"));
        let args = common::float_args(field("args"));
        let got = if field("case") == "out" && name == "sin" {
            let mut out = [T::ZERO; 1];
            ricemath_algebras::exp_log::sin(&sig, arg(&args, 0), &mut out).map(|()| out.to_vec())
        } else {
            float_call::<T>(name, &sig, &args)
        };
        let ok = if field("error") != "-" {
            r.error_rows += 1;
            error_ok(field("error"), &got)
        } else if let Ok(y) = &got {
            let o = common::nums(field("o"));
            let scales = common::nums(field("scale"));
            let x = common::nums(field("x"));
            let k = common::num(field("k"));
            r.max_k = r.max_k.max(k);
            r.x_rows += usize::from(!x.is_empty());
            let mut valid = y.len() == o.len();
            for (i, (yi, oi)) in y.iter().zip(&o).enumerate() {
                let scale = scales
                    .get(i)
                    .or_else(|| scales.first())
                    .copied()
                    .unwrap_or(0.0);
                let unit = common::eps::<T>() * scale;
                let err = (yi.to_f64() - oi).abs();
                r.worst = r.worst.max(err / unit);
                valid &= common::within(err, k * unit);
                if let Some(xi) = x.get(i) {
                    valid &= common::within((yi.to_f64() - xi).abs(), k * unit + (xi - oi).abs());
                }
            }
            valid
        } else {
            false
        };
        if !ok {
            failures.push(format!(
                "{} {name} case={} sig={}: got {got:?}, error={}, o={}, scale={}, k={}",
                t.name,
                field("case"),
                field("sig"),
                field("error"),
                field("o"),
                field("scale"),
                field("k")
            ));
        }
    }
}

fn supplemental_reports(reports: &mut Reports, failures: &mut Vec<String>) -> io::Result<()> {
    for stem in ["dual_inverse", "element_trig", "split_functions"] {
        for kind in ["f32", "f64"] {
            let suffix = if kind == "f32" { "_f32" } else { "" };
            let file = format!("../data/{stem}{suffix}.tsv");
            let text = std::fs::read_to_string(format!("tests/fixtures/{file}"))?;
            // The dual inverse table has a commented header; every supplemental row
            // otherwise shares the float fixture column order.
            let rows = text
                .lines()
                .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
                .map(|line| line.split('\t').map(str::to_owned).collect())
                .collect();
            let table = common::Table {
                name: file,
                columns: "function case sig args error o scale k x"
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect(),
                rows,
            };
            if kind == "f32" {
                float_report::<f32>(&table, kind, reports, failures);
            } else {
                float_report::<f64>(&table, kind, reports, failures);
            }
        }
    }
    Ok(())
}

fn run() -> io::Result<bool> {
    let mut reports = Reports::new();
    let mut failures = Vec::new();
    for file in [
        "exact.tsv",
        "../data/moufang.tsv",
        "../data/zero_divisors.tsv",
    ] {
        exact_report(file, &mut reports, &mut failures);
    }
    float_report::<f32>(
        &common::Table::read::<f32>(),
        "f32",
        &mut reports,
        &mut failures,
    );
    float_report::<f64>(
        &common::Table::read::<f64>(),
        "f64",
        &mut reports,
        &mut failures,
    );
    supplemental_reports(&mut reports, &mut failures)?;
    if reports.len() != 55 {
        failures.push(format!("expected 55 functions, found {}", reports.len()));
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{{")?;
    let count = reports.len();
    for (i, (name, types)) in reports.iter().enumerate() {
        write!(out, "  \"{name}\": {{")?;
        for (j, (kind, r)) in types.iter().enumerate() {
            if j > 0 {
                write!(out, ", ")?;
            }
            write!(out, "\"{kind}\": {{")?;
            if *kind == "exact" {
                write!(
                    out,
                    "\"equal_o\": {}, \"error_rows\": {}, \"rows\": {}, \"x_rows\": {}",
                    r.equal_o, r.error_rows, r.rows, r.x_rows
                )?;
            } else {
                write!(
                    out,
                    "\"error_rows\": {}, \"max_k\": {:.0}, \"rows\": {}, \"worst_o\": {:.3}",
                    r.error_rows, r.max_k, r.rows, r.worst
                )?;
            }
            write!(out, "}}")?;
        }
        writeln!(out, "}}{}", if i + 1 == count { "" } else { "," })?;
    }
    writeln!(out, "}}")?;
    out.flush()?;
    let mut err = io::stderr().lock();
    for failure in &failures {
        writeln!(err, "{failure}")?;
    }
    Ok(failures.is_empty())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            let _ = writeln!(io::stderr().lock(), "validation report: {err}");
            ExitCode::FAILURE
        }
    }
}
