//! Deterministic validation of all 65 public functions against the generated fixture rows.
#[path = "../tests/common/mod.rs"]
mod common;

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::ExitCode;

use ricemath_algebras::{
    Error, Float, Scalar, Signature, associator, basis_product, commutator, conj, cross7, div_left,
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

fn sedenion_call(name: &str, v: &[i64]) -> Result<Vec<i128>, Error> {
    use ricemath_algebras::zero_divisors::{
        ZeroDivisorTest, annihilator, annihilator_float, is_zero_divisor, is_zero_divisor_float,
        left_determinant, zero_divisor_planes, zero_divisor_quartic,
    };
    let floats = || -> Result<Vec<f64>, Error> {
        v.iter()
            .map(|&x| {
                i32::try_from(x)
                    .map(f64::from)
                    .map_err(|_| Error::InvalidInput {
                        name: "fixture",
                        reason: "float reference input exceeds i32",
                    })
            })
            .collect()
    };
    Ok(match name {
        "zero_divisor_quartic" => vec![i128::from(zero_divisor_quartic(v)?)],
        "left_determinant" => vec![i128::from(left_determinant(v)?)],
        "is_zero_divisor" => common::flag(is_zero_divisor(v)?),
        "annihilator" => {
            let mut out = [[0_i64; 16]; 16];
            vec![i128::try_from(annihilator(v, &mut out)?).unwrap_or_default()]
        }
        "is_zero_divisor_float" => vec![match is_zero_divisor_float(&floats()?)? {
            ZeroDivisorTest::Yes => 1,
            ZeroDivisorTest::No => 0,
            ZeroDivisorTest::Unknown => -1,
        }],
        "annihilator_float" => {
            let mut out = [[0.0_f64; 16]; 16];
            vec![i128::try_from(annihilator_float(&floats()?, &mut out)?).unwrap_or_default()]
        }
        "zero_divisor_planes" => zero_divisor_planes()
            .into_iter()
            .flatten()
            .map(i128::from)
            .collect(),
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown sedenion function",
            });
        }
    })
}

fn exact_call(name: &str, s: &Signature, a: &[Vec<i64>]) -> Result<Vec<i128>, Error> {
    let x = arg(a, 0);
    let y = arg(a, 1);
    let v = match name {
        "moufang_left" | "moufang_right" | "moufang_middle" => {
            use ricemath_algebras::division::{moufang_left, moufang_middle, moufang_right};
            let f = match name {
                "moufang_left" => moufang_left,
                "moufang_right" => moufang_right,
                _ => moufang_middle,
            };
            common::ternary(s, x, y, arg(a, 2), f)?
        }
        "zero_divisor_quartic"
        | "left_determinant"
        | "is_zero_divisor"
        | "is_zero_divisor_float"
        | "annihilator"
        | "annihilator_float"
        | "zero_divisor_planes" => {
            return sedenion_call(name, x);
        }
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

fn coefficient_args(text: &str) -> Result<Vec<ricemath_algebras::Fraction>, Error> {
    text.split(';')
        .map(|value| {
            let error = || Error::InvalidInput {
                name: "fixture",
                reason: "invalid rational coefficient",
            };
            let (a, _) = value.split_once(',').ok_or_else(error)?;
            let (n, d) = a.split_once('/').ok_or_else(error)?;
            ricemath_algebras::Fraction::new(
                n.parse().map_err(|_| error())?,
                d.parse().map_err(|_| error())?,
            )
        })
        .collect()
}

fn coefficient_report(reports: &mut Reports, failures: &mut Vec<String>) {
    use ricemath_algebras::Fraction;
    use ricemath_algebras::division::{div_left_exact, div_right_exact, inverse_exact};
    let table = common::Table::read_file("coefficients.tsv");
    for row in &table.rows {
        let field = |key| row.get(table.col(key)).map_or("", String::as_str);
        let name = field("function");
        if field("d") != "0" || name == "mul" {
            continue;
        }
        let stats = reports
            .entry(name.into())
            .or_default()
            .entry("exact")
            .or_default();
        stats.rows += 1;
        let call = || -> Result<Vec<Fraction>, Error> {
            let gammas = if field("gammas") == "-" {
                vec![]
            } else {
                field("gammas")
                    .split(',')
                    .map(str::parse::<i8>)
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| Error::InvalidInput {
                        name: "fixture",
                        reason: "invalid gamma",
                    })?
            };
            let sig = Signature::new(&gammas)?;
            let a = coefficient_args(field("a"))?;
            let b = coefficient_args(field("b"))?;
            let mut out = vec![Fraction::ZERO; sig.dim()];
            match name {
                "inverse_exact" => inverse_exact(&sig, &b, &mut out)?,
                "div_right_exact" => div_right_exact(&sig, &a, &b, &mut out)?,
                _ => div_left_exact(&sig, &a, &b, &mut out)?,
            }
            Ok(out)
        };
        let got = call();
        let ok = if field("expected") == "NoValue" {
            stats.error_rows += 1;
            error_ok("NoValue", &got)
        } else {
            let equal = got.is_ok() && got == coefficient_args(field("expected"));
            stats.equal_o += usize::from(equal);
            equal
        };
        if !ok {
            failures.push(format!("coefficients.tsv {name}: {got:?}"));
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

fn float_reports<T: Float>(
    kind: &'static str,
    reports: &mut Reports,
    failures: &mut Vec<String>,
) -> io::Result<()> {
    for stem in [
        "values",
        "../data/dual_inverse",
        "../data/element_trig",
        "../data/split_functions",
    ] {
        let suffix = if kind == "f32" { "_f32" } else { "" };
        let file = format!("{stem}{suffix}.tsv");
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
        float_report::<T>(&table, kind, reports, failures);
    }
    Ok(())
}

fn run() -> io::Result<bool> {
    let mut reports = Reports::new();
    let mut failures = Vec::new();
    coefficient_report(&mut reports, &mut failures);
    for file in [
        "exact.tsv",
        "sedenion.tsv",
        "../data/moufang.tsv",
        "../data/zero_divisors.tsv",
    ] {
        exact_report(file, &mut reports, &mut failures);
    }
    float_reports::<f32>("f32", &mut reports, &mut failures)?;
    float_reports::<f64>("f64", &mut reports, &mut failures)?;
    if reports.len() != 65 {
        failures.push(format!("expected 65 functions, found {}", reports.len()));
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
