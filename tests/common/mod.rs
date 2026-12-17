//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! [`replay_exact`] runs one function over all its rows of `tests/fixtures/exact.tsv` (`i64`
//! inputs) and asks for equality. [`replay_float`] runs one function over all its rows of
//! `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32) with the bound of each component
//! of each row. The rules of the routes O and X are written in the header of each fixture file
//! and in the docs of the two helpers. A helper collects every failed check and panics at the
//! end with the text `failed rows` and the list. `tests/replay_guard.rs` proves that the
//! helpers reject wrong results.
//!
//! A function under test is given as a closure `|sig, args|` that returns the result as a
//! vector: `sig` is the signature of the row (the reals when the field is `-`) and `args` the
//! input arguments (one vector per argument, in the order of the signature of the function).
//! Helpers: [`unary`], [`binary`], [`ternary`] call a slice function with an output vector of
//! the right length; [`arr`] makes a fixed array from an argument; [`wide`] turns `i64` results
//! into `i128`; [`flag`] a `bool`; [`small`] an `i8`. Examples:
//! `|s, a| common::binary(s, &a[0], &a[1], cd::mul::<i64>).map(|v| common::wide(&v))`,
//! `|_, a| dual::dual_sin(&common::arr(&a[0])).map(|v| v.to_vec())`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test
//! file that uses only some of them. The replay helpers are compiled only for tests, because
//! the validation example includes this file and replays the rows itself.

use std::fs;
use std::path::PathBuf;

use ricemath_algebras::{Error, Float, Scalar, Signature};

/// Stops the test with `message` as the panic text (the helpers fail a test by panic).
#[cfg(test)]
#[track_caller]
fn fail(message: core::fmt::Arguments<'_>) -> ! {
    panic!("{message}")
}

/// The validation report example is not a test: it writes `message` to standard error and ends
/// with the exit code of a panic.
#[cfg(not(test))]
fn fail(message: core::fmt::Arguments<'_>) -> ! {
    use std::io::Write;
    // The process ends here; a failed write to standard error has no other place to go.
    let _ = writeln!(std::io::stderr(), "{message}");
    std::process::exit(101)
}

/// The field `i` of a row. Test-only: the validation example reads rows on its own.
#[cfg(test)]
fn cell(row: &[String], i: usize) -> &str {
    row.get(i)
        .unwrap_or_else(|| fail(format_args!("no field {i} in row {row:?}")))
}

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    /// Test-only: the validation example names the files it reads.
    #[cfg(test)]
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| fail(format_args!("{}: {e}", path.display())));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| fail(format_args!("{name}: no column line")))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| fail(format_args!("{}: no column {column}", self.name)))
    }
}

/// A number field (shortest round-trip decimal text; `nan` and `inf` are accepted).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| fail(format_args!("bad number {field:?}: {e}")))
}

/// The numbers of a field with `;` between them (`-` is none).
pub(crate) fn nums(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field.split(';').map(num).collect()
}

/// The exact integers of a field with `;` between them (`-` is none).
pub(crate) fn exact(field: &str) -> Vec<i128> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| fail(format_args!("bad integer {v:?}: {e}")))
        })
        .collect()
}

/// The signature of a field `m:g1,...,gm` (`-` and `0:` are the reals).
pub(crate) fn sig(field: &str) -> Signature {
    if field == "-" {
        return Signature::REAL;
    }
    let (_, gs) = field
        .split_once(':')
        .unwrap_or_else(|| fail(format_args!("bad signature {field:?}")));
    let g: Vec<i8> = gs
        .split(',')
        .filter(|t| !t.is_empty())
        .map(|t| {
            t.parse()
                .unwrap_or_else(|e| fail(format_args!("bad signature entry {t:?}: {e}")))
        })
        .collect();
    Signature::new(&g).unwrap_or_else(|e| fail(format_args!("{field}: {e}")))
}

/// The `i64` arguments of the field `args` (`|` between arguments).
pub(crate) fn int_args(field: &str) -> Vec<Vec<i64>> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split('|')
        .map(|g| {
            exact(g)
                .into_iter()
                .map(|v| {
                    i64::try_from(v).unwrap_or_else(|e| fail(format_args!("bad i64 {v}: {e}")))
                })
                .collect()
        })
        .collect()
}

/// The float arguments of the field `args`, as values of `T` (the inputs are values of `T`).
pub(crate) fn float_args<T: Float>(field: &str) -> Vec<Vec<T>> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split('|')
        .map(|g| nums(g).into_iter().map(T::from_f64).collect())
        .collect()
}

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// A fixed array from an argument (panics on a length that differs).
pub(crate) fn arr<S: Copy, const N: usize>(v: &[S]) -> [S; N] {
    v.try_into()
        .unwrap_or_else(|_| fail(format_args!("expected {N} values, got {}", v.len())))
}

/// `i64` results as `i128`.
pub(crate) fn wide(v: &[i64]) -> Vec<i128> {
    v.iter().map(|&x| i128::from(x)).collect()
}

/// A `bool` result as `[1]` or `[0]`.
pub(crate) fn flag(b: bool) -> Vec<i128> {
    vec![i128::from(b)]
}

/// An `i8` result as one value.
pub(crate) fn small(v: i8) -> Vec<i128> {
    vec![i128::from(v)]
}

/// The type of a slice function with one element argument and an output slice.
pub(crate) type Unary<S> = fn(&Signature, &[S], &mut [S]) -> Result<(), Error>;
/// The type of a slice function with two element arguments and an output slice.
pub(crate) type Binary<S> = fn(&Signature, &[S], &[S], &mut [S]) -> Result<(), Error>;
/// The type of a slice function with three element arguments and an output slice.
pub(crate) type Ternary<S> = fn(&Signature, &[S], &[S], &[S], &mut [S]) -> Result<(), Error>;

/// Calls `f(sig, a, out)` with an output of `len` values and returns it.
pub(crate) fn unary<S: Scalar>(
    sig: &Signature,
    a: &[S],
    len: usize,
    f: Unary<S>,
) -> Result<Vec<S>, Error> {
    let mut out = vec![S::ZERO; len];
    f(sig, a, &mut out)?;
    Ok(out)
}

/// Calls `f(sig, a, b, out)` with an output of `sig.dim()` values and returns it.
pub(crate) fn binary<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    f: Binary<S>,
) -> Result<Vec<S>, Error> {
    let mut out = vec![S::ZERO; sig.dim()];
    f(sig, a, b, &mut out)?;
    Ok(out)
}

/// Calls `f(sig, a, b, c, out)` with an output of `sig.dim()` values and returns it.
pub(crate) fn ternary<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    c: &[S],
    f: Ternary<S>,
) -> Result<Vec<S>, Error> {
    let mut out = vec![S::ZERO; sig.dim()];
    f(sig, a, b, c, &mut out)?;
    Ok(out)
}

/// Panics with the list of failures, if there is one. Test-only.
#[cfg(test)]
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale_i` (float rows only).
    pub(crate) worst: f64,
}

/// Checks an error row: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
/// `Error::InvalidInput` with that name. Test-only.
#[cfg(test)]
fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays every row of the function `function` of `exact.tsv` through `f(sig, args)`.
///
/// - Column `error`: as in [`error_ok`].
/// - Route O, other rows: the result equals `o` (the same length, every integer equal).
/// - Route X: the result equals `x` where the row has `x` (the generator checked `x == o`).
#[cfg(test)]
pub(crate) fn replay_exact<F: Fn(&Signature, &[Vec<i64>]) -> Result<Vec<i128>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read_file("exact.tsv");
    let (cf, cc, cs, ca) = (
        t.col("function"),
        t.col("case"),
        t.col("sig"),
        t.col("args"),
    );
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| cell(r, cf) == function) {
        report.rows += 1;
        let at = format!(
            "{} {function} case={} sig={}",
            t.name,
            cell(r, cc),
            cell(r, cs)
        );
        let got = f(&sig(cell(r, cs)), &int_args(cell(r, ca)));
        let want = cell(r, ce);
        if want != "-" {
            report.error_rows += 1;
            if !error_ok(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(y) => {
                let o = cell(r, co);
                if y != exact(o) {
                    failures.push(format!("{at}: route O: got {y:?}, oracle {o}"));
                }
                let x = cell(r, cx);
                if x != "-" {
                    report.x_rows += 1;
                    if y != exact(x) {
                        failures.push(format!("{at}: route X: got {y:?}, x {x}"));
                    }
                }
            }
            Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    // Test builds only: the harness captures it, and the example never replays.
    #[cfg(test)]
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// The bound of component `i`: `k * eps * scale_i` (one scale value is used for every
/// component). Test-only.
#[cfg(test)]
fn bound_of(scales: &[f64], i: usize, k: f64, eps: f64) -> f64 {
    let s = scales
        .get(i)
        .or_else(|| scales.first())
        .copied()
        .unwrap_or(0.0);
    k * eps * s
}

/// Replays every row of the function `function` of the float file of `T` through
/// `f(sig, args)`.
///
/// - Column `error`: as in [`error_ok`].
/// - Route O, other rows: the result has as many values as `o`, and for each component
///   `|y_i - o_i| <= k * eps * scale_i`.
/// - Route X: `|y_i - x_i| <= k * eps * scale_i + |x_i - o_i|` where the row has `x`.
#[cfg(test)]
pub(crate) fn replay_float<T: Float, F: Fn(&Signature, &[Vec<T>]) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cc, cs, ca) = (
        t.col("function"),
        t.col("case"),
        t.col("sig"),
        t.col("args"),
    );
    let (ce, co, csc, ck, cx) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| cell(r, cf) == function) {
        report.rows += 1;
        let at = format!(
            "{} {function} case={} sig={}",
            t.name,
            cell(r, cc),
            cell(r, cs)
        );
        let got = f(&sig(cell(r, cs)), &float_args::<T>(cell(r, ca)));
        let want = cell(r, ce);
        if want != "-" {
            report.error_rows += 1;
            if !error_ok(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        let o = nums(cell(r, co));
        let y: Vec<f64> = match got {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                continue;
            }
        };
        if y.len() != o.len() {
            failures.push(format!("{at}: {} values, oracle {}", y.len(), o.len()));
            continue;
        }
        let (scales, k, x) = (nums(cell(r, csc)), num(cell(r, ck)), nums(cell(r, cx)));
        if !x.is_empty() {
            report.x_rows += 1;
        }
        for (i, (&yi, &oi)) in y.iter().zip(&o).enumerate() {
            let bound = bound_of(&scales, i, k, eps::<T>());
            let err = (yi - oi).abs();
            report.worst = report.worst.max(err / (bound / k));
            if !within(err, bound) {
                failures.push(format!(
                    "{at}: route O: component {i}: {yi:e}, oracle {oi:e}, bound {bound:e}"
                ));
            }
            if let Some(&xi) = x.get(i) {
                if !within((yi - xi).abs(), bound + (xi - oi).abs()) {
                    failures.push(format!("{at}: route X: component {i}: {yi:e}, x {xi:e}"));
                }
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    // Test builds only: the harness captures it, and the example never replays.
    #[cfg(test)]
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `|a - b| <= k * eps * max(1, |b|)` in the type `T` (a helper for the route P tests).
#[cfg(test)]
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs().max(1.0),
    )
}

/// Names every helper, so that none is dead code in a test file that uses only some.
#[test]
fn common_helpers_are_used() {
    assert!(Table::read::<f64>().rows.len() > 500);
    assert!(Table::read::<f32>().rows.len() > 500);
    assert!(Table::read_file("exact.tsv").rows.len() > 1000);
    assert!(within(num("1.5"), 2.0) && eps::<f32>() > eps::<f64>());
    assert!(num("nan").is_nan() && num("inf").is_infinite());
    assert_eq!(nums("-").len() + exact("-").len() + int_args("-").len(), 0);
    assert_eq!(int_args("1;2|3"), vec![vec![1, 2], vec![3]]);
    assert_eq!(float_args::<f32>("0.5|-"), vec![vec![0.5], vec![]]);
    assert_eq!(float_args::<f64>("-").len(), 0);
    assert_eq!(sig("2:-1,-1"), Signature::QUATERNION);
    assert_eq!((sig("0:"), sig("-")), (Signature::REAL, Signature::REAL));
    assert_eq!(arr::<i64, 2>(&[1, 2]), [1, 2]);
    assert_eq!(wide(&[-3]), vec![-3]);
    assert_eq!(
        (flag(true), flag(false), small(-1)),
        (vec![1], vec![0], vec![-1])
    );
    assert!(close(1.0_f64, 1.0, 0.0));
    finish("none", &[]);
}

/// Names the call helpers and the replay helpers.
#[test]
fn common_call_helpers_are_used() {
    let q = Signature::QUATERNION;
    let m = ricemath_algebras::cd::mul::<i64>;
    let c = ricemath_algebras::cd::conj::<i64>;
    assert_eq!(
        binary(&q, &[0, 1, 0, 0], &[0, 0, 1, 0], m),
        Ok(vec![0, 0, 0, 1])
    );
    assert_eq!(unary(&q, &[1, 2, 3, 4], 4, c), Ok(vec![1, -2, -3, -4]));
    assert_eq!(
        ternary(
            &q,
            &[0, 1, 0, 0],
            &[0, 0, 1, 0],
            &[0, 0, 0, 1],
            |s, a, b, _, out| { ricemath_algebras::cd::mul::<i64>(s, a, b, out) }
        ),
        Ok(vec![0, 0, 0, 1])
    );
    let r = replay_float::<f64, _>("mul", |s, a| {
        binary(s, &a[0], &a[1], ricemath_algebras::cd::mul::<f64>)
    });
    assert!(r.rows > 0 && r.worst >= 0.0);
    let e = replay_exact("norm", |s, a| {
        ricemath_algebras::cd::norm(s, &a[0]).map(|v| vec![i128::from(v)])
    });
    assert!(e.rows > 0);
    assert_eq!(Report::default().rows, 0);
    assert!((bound_of(&[2.0], 3, 4.0, 0.5) - 4.0).abs() < 1e-12);
    assert!(error_ok::<()>(
        "NoValue",
        &Err(Error::NoValue { reason: "x" })
    ));
}
