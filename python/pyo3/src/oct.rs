// Copyright (c) 2026 Kevin J. Rice
//! The compiled form of the functions of `src/integral.rs`, `src/zero_divisors.rs` and
//! `src/octonion_symmetry.rs`: the names, inputs, results and exceptions of
//! `python/pyrmathalgebras/_oct.py`. Elements and matrices are sequences of numbers (a matrix is 64
//! numbers, row by row); results are tuples. The error position is that of the C parameter list.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_algebras::exact::Fraction;
use ricemath_algebras::integral as ig;
use ricemath_algebras::octonion_symmetry as sym;
use ricemath_algebras::zero_divisors as zd;
use ricemath_algebras::{Error, Signature};

use super::functions::Params;
use super::functions::add;

/// Runs `f` as `functions::run` and converts the result into the Python form `R`.
fn run<T: Send, R: From<T>>(
    module: &Bound<'_, PyModule>,
    params: Params,
    f: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<R> {
    super::functions::run(module, params, f).map(R::from)
}

/// A tuple of numbers (the ctypes layer gives tuples).
struct Tup<T>(Vec<T>);

impl<T> From<Vec<T>> for Tup<T> {
    fn from(v: Vec<T>) -> Self {
        Self(v)
    }
}

impl<'py, T: IntoPyObject<'py>> IntoPyObject<'py> for Tup<T> {
    type Target = PyTuple;
    type Output = Bound<'py, PyTuple>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> PyResult<Self::Output> {
        PyTuple::new(py, self.0)
    }
}

/// A pair of tuples of numbers.
struct Pair<T>(Vec<T>, Vec<T>);

impl<T> From<(Vec<T>, Vec<T>)> for Pair<T> {
    fn from(v: (Vec<T>, Vec<T>)) -> Self {
        Self(v.0, v.1)
    }
}

impl<'py, T: IntoPyObject<'py>> IntoPyObject<'py> for Pair<T> {
    type Target = PyTuple;
    type Output = Bound<'py, PyTuple>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> PyResult<Self::Output> {
        PyTuple::new(py, [tup(py, self.0)?, tup(py, self.1)?])
    }
}

/// The C parameter names of one C function, in C order (as the `names!` list of the C library).
macro_rules! params {
    ($($n:ident),*) => { &[$(&[stringify!($n)]),*] };
}

/// The items of a sequence of numbers.
fn items<'py, T: FromPyObjectOwned<'py>>(value: &Bound<'py, PyAny>) -> PyResult<Vec<T>> {
    value.len()?;
    value
        .try_iter()?
        .map(|item| item?.extract::<T>().map_err(Into::into))
        .collect()
}

/// A fixed array; another length raises the `ValueError` of the ctypes layer.
fn fixed<'py, T: FromPyObjectOwned<'py>, const N: usize>(
    key: &str,
    value: &Bound<'py, PyAny>,
) -> PyResult<[T; N]> {
    <[T; N]>::try_from(items::<T>(value)?)
        .map_err(|_| PyValueError::new_err(format!("{key} needs {N} numbers")))
}

/// The gammas of a signature; a value other than -1, 0 or 1 gives `[2]`, as in the ctypes layer.
fn gammas(sig: &Bound<'_, PyAny>) -> PyResult<Vec<i8>> {
    let values = items::<i64>(sig)?;
    if values.iter().any(|v| !(-1..=1).contains(v)) {
        return Ok(vec![2]);
    }
    Ok(values
        .into_iter()
        .filter_map(|v| i8::try_from(v).ok())
        .collect())
}

/// A tuple of numbers.
fn tup<'py, T: IntoPyObject<'py>>(py: Python<'py>, v: Vec<T>) -> PyResult<Bound<'py, PyTuple>> {
    PyTuple::new(py, v)
}

/// A tuple of tuples of `width` numbers.
fn rows<'py, T: IntoPyObject<'py> + Copy>(
    py: Python<'py>,
    flat: &[T],
    width: usize,
) -> PyResult<Bound<'py, PyTuple>> {
    let parts = flat
        .chunks(width.max(1))
        .map(|c| tup(py, c.to_vec()))
        .collect::<PyResult<Vec<_>>>()?;
    PyTuple::new(py, parts)
}

/// The flat form of a matrix.
fn flat<T: Copy>(m: &[[T; 8]]) -> Vec<T> {
    m.iter().flatten().copied().collect()
}

/// The matrix of 64 numbers.
fn matrix<'py, T: FromPyObjectOwned<'py> + Copy + Default>(
    key: &str,
    value: &Bound<'py, PyAny>,
) -> PyResult<[[T; 8]; 8]> {
    let v = items::<T>(value)?;
    if v.len() != 64 {
        return Err(PyValueError::new_err(format!("{key} needs 64 numbers")));
    }
    let mut m = [[T::default(); 8]; 8];
    for (row, src) in m.iter_mut().zip(v.chunks_exact(8)) {
        row.copy_from_slice(src);
    }
    Ok(m)
}

/// The triple of 24 numbers.
fn triple<'py, T: FromPyObjectOwned<'py> + Copy + Default>(
    value: &Bound<'py, PyAny>,
) -> PyResult<[[T; 8]; 3]> {
    let v = items::<T>(value)?;
    if v.len() != 24 {
        return Err(PyValueError::new_err("u needs 24 numbers"));
    }
    let mut t = [[T::default(); 8]; 3];
    for (row, src) in t.iter_mut().zip(v.chunks_exact(8)) {
        row.copy_from_slice(src);
    }
    Ok(t)
}

/// The side code of the C library: 0 is left, 1 is right.
fn side_of(code: i32) -> Result<zd::Side, Error> {
    match code {
        0 => Ok(zd::Side::Left),
        1 => Ok(zd::Side::Right),
        _ => Err(Error::InvalidInput {
            name: "side",
            reason: "0 is left, 1 is right",
        }),
    }
}

/// The fractions of 4 or 8 values.
fn ratios<const N: usize>(value: &Bound<'_, PyAny>) -> PyResult<(Vec<i64>, Vec<i64>)> {
    value.len()?;
    let fractions = value.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    if fractions.len() != N {
        return Err(PyValueError::new_err(format!("p needs {N} numbers")));
    }
    let py = value.py();
    let fraction = py.import("fractions")?.getattr("Fraction")?;
    let mut parts = (Vec::new(), Vec::new());
    for f in fractions {
        let f = fraction.call1((f,))?;
        parts.0.push(f.getattr("numerator")?.extract::<i64>()?);
        parts.1.push(f.getattr("denominator")?.extract::<i64>()?);
    }
    Ok(parts)
}

/// The exact fractions of numerators and denominators.
fn to_ratios<const N: usize>(parts: &(Vec<i64>, Vec<i64>)) -> Result<[Fraction; N], Error> {
    let v = parts
        .0
        .iter()
        .zip(&parts.1)
        .map(|(x, y)| ricemath_algebras::exact::fraction(i128::from(*x), i128::from(*y)))
        .collect::<Result<Vec<_>, Error>>()?;
    <[Fraction; N]>::try_from(v).map_err(|_| Error::InvalidInput {
        name: "num",
        reason: "wrong length",
    })
}

/// A function of one fixed integer element: `$name(x)`.
macro_rules! int_fn {
    ($(#[$m:meta])* $name:ident($($arg:ident: $n:literal),*) -> $out:ty, $params:expr, |$($v:ident),*| $body:expr) => {
        $(#[$m])*
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<$out> {
            $(let $arg = fixed::<i64, $n>(stringify!($arg), $arg)?;)*
            run(module, $params, move || { let ($($v,)*) = ($($arg,)*); $body })
        }
    };
}

int_fn!(
    /// `is_hurwitz(x)`.
    is_hurwitz(x: 4) -> bool, params!(x, out), |x| Ok(ig::is_hurwitz(&x))
);
int_fn!(
    /// `hurwitz_mul(a, b)`.
    hurwitz_mul(a: 4, b: 4) -> Tup<i64>, params!(a, b, out),
    |a, b| ig::hurwitz_mul(&a, &b).map(|r| r.to_vec())
);
int_fn!(
    /// `hurwitz_norm(a)`.
    hurwitz_norm(a: 4) -> i64, params!(a, out), |a| ig::hurwitz_norm(&a)
);
int_fn!(
    /// `hurwitz_unit`-free helper is not needed; `hurwitz_div_rem_right(a, b)`.
    hurwitz_div_rem_right(a: 4, b: 4) -> Pair<i64>, params!(a, b, quotient, remainder),
    |a, b| ig::hurwitz_div_rem_right(&a, &b).map(|(q, r)| (q.to_vec(), r.to_vec()))
);
int_fn!(
    /// `hurwitz_div_rem_left(a, b)`.
    hurwitz_div_rem_left(a: 4, b: 4) -> Pair<i64>, params!(a, b, quotient, remainder),
    |a, b| ig::hurwitz_div_rem_left(&a, &b).map(|(q, r)| (q.to_vec(), r.to_vec()))
);

/// A function of an order and fixed integer elements.
macro_rules! order_fn {
    ($(#[$m:meta])* $name:ident($($arg:ident),*) -> $out:ty, $params:expr, |$o:ident, $($v:ident),*| $body:expr) => {
        $(#[$m])*
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, order: usize, $($arg: &Bound<'_, PyAny>),*) -> PyResult<$out> {
            $(let $arg = fixed::<i64, 8>(stringify!($arg), $arg)?;)*
            run(module, $params, move || { let $o = order; let ($($v,)*) = ($($arg,)*); $body })
        }
    };
}

order_fn!(
    /// `is_integral_octonion(order, x)`.
    is_integral_octonion(x) -> bool, params!(order, x, out), |o, x| ig::is_integral_octonion(o, &x)
);
order_fn!(
    /// `integral_octonion_mul(order, a, b)`.
    integral_octonion_mul(a, b) -> Tup<i64>, params!(order, a, b, out),
    |o, a, b| ig::integral_octonion_mul(o, &a, &b).map(|r| r.to_vec())
);
order_fn!(
    /// `octonion_norm(order, a)`.
    octonion_norm(a) -> i64, params!(order, a, out), |o, a| ig::octonion_norm(o, &a)
);
order_fn!(
    /// `octonion_div_rem_right(order, a, b)`.
    octonion_div_rem_right(a, b) -> Pair<i64>, params!(order, a, b, quotient, remainder),
    |o, a, b| ig::octonion_div_rem_right(o, &a, &b).map(|(q, r)| (q.to_vec(), r.to_vec()))
);
order_fn!(
    /// `octonion_div_rem_left(order, a, b)`.
    octonion_div_rem_left(a, b) -> Pair<i64>, params!(order, a, b, quotient, remainder),
    |o, a, b| ig::octonion_div_rem_left(o, &a, &b).map(|(q, r)| (q.to_vec(), r.to_vec()))
);

/// `hurwitz_count(n)`.
#[pyfunction]
#[pyo3(pass_module)]
fn hurwitz_count(module: &Bound<'_, PyModule>, n: u64) -> PyResult<u64> {
    run(module, params!(n, out), move || ig::hurwitz_count(n))
}

/// `octonion_count(n)`.
#[pyfunction]
#[pyo3(pass_module)]
fn octonion_count(module: &Bound<'_, PyModule>, n: u64) -> PyResult<u64> {
    run(module, params!(n, out), move || ig::octonion_count(n))
}

/// `hurwitz_for_each(n)`: every Hurwitz quaternion of norm `n`.
#[pyfunction]
#[pyo3(pass_module)]
fn hurwitz_for_each<'py>(module: &Bound<'py, PyModule>, n: u64) -> PyResult<Bound<'py, PyTuple>> {
    let all: Vec<_> = run(module, params!(n, callback, ctx), move || {
        let mut all = Vec::new();
        ig::hurwitz_for_each(n, &mut |x| all.extend_from_slice(x))?;
        Ok(all)
    })?;
    rows(module.py(), &all, 4)
}

/// `octonion_for_each(order, n)`: every integral octonion of `order` and norm `n`.
#[pyfunction]
#[pyo3(pass_module)]
fn octonion_for_each<'py>(
    module: &Bound<'py, PyModule>,
    order: usize,
    n: u64,
) -> PyResult<Bound<'py, PyTuple>> {
    let all: Vec<_> = run(module, params!(order, n, callback, ctx), move || {
        let mut all = Vec::new();
        ig::octonion_for_each(order, n, &mut |x| all.extend_from_slice(x))?;
        Ok(all)
    })?;
    rows(module.py(), &all, 8)
}

/// `hurwitz_unit(index)`.
#[pyfunction]
#[pyo3(pass_module)]
fn hurwitz_unit(module: &Bound<'_, PyModule>, index: usize) -> PyResult<Tup<i64>> {
    run(module, params!(index, out), move || {
        ig::hurwitz_unit(index).map(|r| r.to_vec())
    })
}

/// `octonion_unit(order, index)`.
#[pyfunction]
#[pyo3(pass_module)]
fn octonion_unit(module: &Bound<'_, PyModule>, order: usize, index: usize) -> PyResult<Tup<i64>> {
    run(module, params!(order, index, out), move || {
        ig::octonion_unit(order, index).map(|r| r.to_vec())
    })
}

/// `hurwitz_nearest(p)`.
#[pyfunction]
#[pyo3(pass_module)]
fn hurwitz_nearest(module: &Bound<'_, PyModule>, p: &Bound<'_, PyAny>) -> PyResult<Tup<i64>> {
    let p = fixed::<f64, 4>("p", p)?;
    run(module, params!(p, out), move || {
        ig::hurwitz_nearest(&p).map(|r| r.to_vec())
    })
}

/// `octonion_nearest(order, p)`.
#[pyfunction]
#[pyo3(pass_module)]
fn octonion_nearest(
    module: &Bound<'_, PyModule>,
    order: usize,
    p: &Bound<'_, PyAny>,
) -> PyResult<Tup<i64>> {
    let p = fixed::<f64, 8>("p", p)?;
    run(module, params!(order, p, out), move || {
        ig::octonion_nearest(order, &p).map(|r| r.to_vec())
    })
}

/// `hurwitz_nearest_exact(p)`.
#[pyfunction]
#[pyo3(pass_module)]
fn hurwitz_nearest_exact(module: &Bound<'_, PyModule>, p: &Bound<'_, PyAny>) -> PyResult<Tup<i64>> {
    let parts = ratios::<4>(p)?;
    run(module, params!(num, den, out), move || {
        ig::hurwitz_nearest_exact(&to_ratios::<4>(&parts)?).map(|r| r.to_vec())
    })
}

/// `octonion_nearest_exact(order, p)`.
#[pyfunction]
#[pyo3(pass_module)]
fn octonion_nearest_exact(
    module: &Bound<'_, PyModule>,
    order: usize,
    p: &Bound<'_, PyAny>,
) -> PyResult<Tup<i64>> {
    let parts = ratios::<8>(p)?;
    run(module, params!(order, num, den, out), move || {
        ig::octonion_nearest_exact(order, &to_ratios::<8>(&parts)?).map(|r| r.to_vec())
    })
}

/// `zero_divisor_work_len(levels)`.
#[pyfunction]
#[pyo3(pass_module)]
fn zero_divisor_work_len(module: &Bound<'_, PyModule>, levels: usize) -> PyResult<usize> {
    run(module, params!(levels, out), move || {
        Ok(zd::zero_divisor_work_len(levels))
    })
}

/// `two_term_zero_divisor_count(levels)`: the numbers of elements and planes.
#[pyfunction]
#[pyo3(pass_module)]
fn two_term_zero_divisor_count(
    module: &Bound<'_, PyModule>,
    levels: usize,
) -> PyResult<(usize, usize)> {
    run(
        module,
        params!(levels, out_elements, out_planes),
        move || zd::two_term_zero_divisor_count(levels),
    )
}

/// `two_term_zero_divisor_planes(levels)`.
#[pyfunction]
#[pyo3(pass_module)]
fn two_term_zero_divisor_planes<'py>(
    module: &Bound<'py, PyModule>,
    levels: usize,
) -> PyResult<Bound<'py, PyTuple>> {
    let planes: Vec<_> = run(
        module,
        params!(levels, out, out_len, out_count),
        move || {
            let (_, count) = zd::two_term_zero_divisor_count(levels)?;
            let mut buffer = vec![[0_u8; 2]; count];
            let total = zd::two_term_zero_divisor_planes(levels, &mut buffer)?;
            Ok(buffer
                .into_iter()
                .take(total)
                .flatten()
                .collect::<Vec<u8>>())
        },
    )?;
    rows(module.py(), &planes, 2)
}

/// The shared inputs of the four zero-divisor functions.
type Zd = (Vec<i8>, i32, usize);

/// The work length for a signature: at most 7 levels, as in the ctypes layer.
fn zd_args(sig: &Bound<'_, PyAny>, side_code: i32) -> PyResult<Zd> {
    let g = gammas(sig)?;
    let levels = g.len().min(7);
    Ok((g, side_code, zd::zero_divisor_work_len(levels)))
}

/// The parameters of the zero-divisor functions of the C library.
const ZD: Params = params!(sig, sig_len, side_code, v, v_len, work, work_len, out);
/// The parameters of the annihilator functions of the C library.
const ZA: Params = params!(
    sig, sig_len, side_code, v, v_len, work, work_len, out, out_len, out_count
);

/// `is_zero_divisor_in(sig, side, v)`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_zero_divisor_in(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    side: i32,
    v: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    let (g, code, work_len) = zd_args(sig, side)?;
    let v = items::<i64>(v)?;
    run(module, ZD, move || {
        let mut work = vec![0_i64; work_len];
        zd::is_zero_divisor_in(&Signature::new(&g)?, side_of(code)?, &v, &mut work)
    })
}

/// `is_zero_divisor_float_in(sig, side, v)`: 1 is a zero divisor, 0 is not, 2 is unknown.
#[pyfunction]
#[pyo3(pass_module)]
fn is_zero_divisor_float_in(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    side: i32,
    v: &Bound<'_, PyAny>,
) -> PyResult<i32> {
    let (g, code, work_len) = zd_args(sig, side)?;
    let v = items::<f64>(v)?;
    run(module, ZD, move || {
        let mut work = vec![0.0_f64; work_len];
        let r = zd::is_zero_divisor_float_in(&Signature::new(&g)?, side_of(code)?, &v, &mut work)?;
        Ok(match r {
            zd::ZeroDivisorTest::Yes => 1,
            zd::ZeroDivisorTest::No => 0,
            zd::ZeroDivisorTest::Unknown => 2,
        })
    })
}

/// `annihilator_in(sig, side, v)`: the rows of the exact basis.
#[pyfunction]
#[pyo3(pass_module)]
fn annihilator_in<'py>(
    module: &Bound<'py, PyModule>,
    sig: &Bound<'py, PyAny>,
    side: i32,
    v: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let (g, code, work_len) = zd_args(sig, side)?;
    let v = items::<i64>(v)?;
    let dim = v.len();
    let basis: Vec<_> = run(module, ZA, move || {
        let mut work = vec![0_i64; work_len];
        let mut out = vec![0_i64; dim.saturating_mul(dim)];
        let n = zd::annihilator_in(
            &Signature::new(&g)?,
            side_of(code)?,
            &v,
            &mut work,
            &mut out,
        )?;
        out.truncate(n.saturating_mul(dim));
        Ok(out)
    })?;
    rows(module.py(), &basis, dim)
}

/// `annihilator_float_in(sig, side, v)`: the rows of the float basis.
#[pyfunction]
#[pyo3(pass_module)]
fn annihilator_float_in<'py>(
    module: &Bound<'py, PyModule>,
    sig: &Bound<'py, PyAny>,
    side: i32,
    v: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let (g, code, work_len) = zd_args(sig, side)?;
    let v = items::<f64>(v)?;
    let dim = v.len();
    let basis: Vec<_> = run(module, ZA, move || {
        let mut work = vec![0.0_f64; work_len];
        let mut out = vec![0.0_f64; dim.saturating_mul(dim)];
        let n = zd::annihilator_float_in(
            &Signature::new(&g)?,
            side_of(code)?,
            &v,
            &mut work,
            &mut out,
        )?;
        out.truncate(n.saturating_mul(dim));
        Ok(out)
    })?;
    rows(module.py(), &basis, dim)
}

/// `annihilator_angles(v, u)`.
#[pyfunction]
#[pyo3(pass_module)]
fn annihilator_angles(
    module: &Bound<'_, PyModule>,
    v: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
) -> PyResult<Tup<f64>> {
    let (v, u) = (items::<f64>(v)?, items::<f64>(u)?);
    run(
        module,
        params!(v, v_len, u, u_len, out, out_len),
        move || {
            let mut out = [0.0_f64; 4];
            zd::annihilator_angles(&v, &u, &mut out)?;
            Ok(out.to_vec())
        },
    )
}

/// `zero_divisor_from_octonions(a, b)`.
#[pyfunction]
#[pyo3(pass_module)]
fn zero_divisor_from_octonions(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Tup<f64>> {
    let (a, b) = (items::<f64>(a)?, items::<f64>(b)?);
    run(
        module,
        params!(a, a_len, b, b_len, out, out_len),
        move || {
            let mut out = [0.0_f64; 16];
            zd::zero_divisor_from_octonions(&a, &b, &mut out)?;
            Ok(out.to_vec())
        },
    )
}

/// The functions of one element type: the float form and the `_i64` form.
macro_rules! sym_fns {
    ($t:ty, $dm:ident, $isd:ident, $isa:ident, $db:ident, $aft:ident, $tm:ident, $tih:ident) => {
        /// `derivation_matrix(a, b)`: 64 numbers.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $dm(
            module: &Bound<'_, PyModule>,
            a: &Bound<'_, PyAny>,
            b: &Bound<'_, PyAny>,
        ) -> PyResult<Tup<$t>> {
            let (a, b) = (fixed::<$t, 8>("a", a)?, fixed::<$t, 8>("b", b)?);
            run(module, params!(a, b, out), move || {
                sym::derivation_matrix(&a, &b).map(|m| flat(&m))
            })
        }
        /// `is_derivation(m)`.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $isd(module: &Bound<'_, PyModule>, m: &Bound<'_, PyAny>) -> PyResult<bool> {
            let m = matrix::<$t>("m", m)?;
            run(module, params!(m, out), move || sym::is_derivation(&m))
        }
        /// `is_automorphism(m)`.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $isa(module: &Bound<'_, PyModule>, m: &Bound<'_, PyAny>) -> PyResult<bool> {
            let m = matrix::<$t>("m", m)?;
            run(module, params!(m, out), move || sym::is_automorphism(&m))
        }
        /// `derivation_basis()`: 14 matrices of 64 numbers.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $db<'py>(module: &Bound<'py, PyModule>) -> PyResult<Bound<'py, PyTuple>> {
            let all: Vec<_> = run(module, params!(out), || {
                Ok(sym::derivation_basis::<$t>()?
                    .iter()
                    .flat_map(|m| flat(m))
                    .collect::<Vec<$t>>())
            })?;
            rows(module.py(), &all, 64)
        }
        /// `automorphism_from_triple(u)`: 64 numbers.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $aft(module: &Bound<'_, PyModule>, u: &Bound<'_, PyAny>) -> PyResult<Tup<$t>> {
            let u = triple::<$t>(u)?;
            run(module, params!(u, out), move || {
                sym::automorphism_from_triple(&u).map(|m| flat(&m))
            })
        }
        /// `triality_matrices(u)`: 3 matrices of 64 numbers.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $tm<'py>(
            module: &Bound<'py, PyModule>,
            u: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyTuple>> {
            let u = fixed::<$t, 8>("u", u)?;
            let all: Vec<_> = run(module, params!(u, out), move || {
                Ok(sym::triality_matrices(&u)?
                    .iter()
                    .flat_map(|m| flat(m))
                    .collect::<Vec<$t>>())
            })?;
            rows(module.py(), &all, 64)
        }
        /// `triality_identity_holds(u, x, y)`.
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $tih(
            module: &Bound<'_, PyModule>,
            u: &Bound<'_, PyAny>,
            x: &Bound<'_, PyAny>,
            y: &Bound<'_, PyAny>,
        ) -> PyResult<bool> {
            let (u, x, y) = (
                fixed::<$t, 8>("u", u)?,
                fixed::<$t, 8>("x", x)?,
                fixed::<$t, 8>("y", y)?,
            );
            run(module, params!(u, x, y, out), move || {
                sym::triality_identity_holds(&u, &x, &y)
            })
        }
    };
}

sym_fns!(
    f64,
    derivation_matrix,
    is_derivation,
    is_automorphism,
    derivation_basis,
    automorphism_from_triple,
    triality_matrices,
    triality_identity_holds
);
sym_fns!(
    i64,
    derivation_matrix_i64,
    is_derivation_i64,
    is_automorphism_i64,
    derivation_basis_i64,
    automorphism_from_triple_i64,
    triality_matrices_i64,
    triality_identity_holds_i64
);

/// `derivation_defect(m)`.
#[pyfunction]
#[pyo3(pass_module)]
fn derivation_defect(module: &Bound<'_, PyModule>, m: &Bound<'_, PyAny>) -> PyResult<f64> {
    let m = matrix::<f64>("m", m)?;
    run(module, params!(m, out), move || sym::derivation_defect(&m))
}

/// `automorphism_defect(m)`.
#[pyfunction]
#[pyo3(pass_module)]
fn automorphism_defect(module: &Bound<'_, PyModule>, m: &Bound<'_, PyAny>) -> PyResult<f64> {
    let m = matrix::<f64>("m", m)?;
    run(module, params!(m, out), move || {
        sym::automorphism_defect(&m)
    })
}

/// `automorphism_from_triple_float(u, tol)`.
#[pyfunction]
#[pyo3(pass_module)]
fn automorphism_from_triple_float(
    module: &Bound<'_, PyModule>,
    u: &Bound<'_, PyAny>,
    tol: f64,
) -> PyResult<Tup<f64>> {
    let u = triple::<f64>(u)?;
    run(module, params!(u, tol, out), move || {
        sym::automorphism_from_triple_float(&u, tol).map(|m| flat(&m))
    })
}

/// `exp_derivation(d)`: the matrix of 64 numbers and the defect.
#[pyfunction]
#[pyo3(pass_module)]
fn exp_derivation(module: &Bound<'_, PyModule>, d: &Bound<'_, PyAny>) -> PyResult<(Tup<f64>, f64)> {
    let d = matrix::<f64>("d", d)?;
    run(module, params!(d, out_m, out_defect), move || {
        sym::exp_derivation(&d).map(|(m, e)| (flat(&m), e))
    })
    .map(|(m, e)| (Tup(m), e))
}

/// Adds the functions of the three modules to the module `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(
        m,
        is_hurwitz,
        is_integral_octonion,
        hurwitz_mul,
        hurwitz_norm,
        integral_octonion_mul,
        octonion_norm,
        hurwitz_count,
        octonion_count,
        hurwitz_for_each,
        octonion_for_each,
        hurwitz_unit,
        octonion_unit,
        hurwitz_nearest,
        hurwitz_nearest_exact,
        octonion_nearest,
        octonion_nearest_exact,
        hurwitz_div_rem_right,
        hurwitz_div_rem_left,
        octonion_div_rem_right,
        octonion_div_rem_left,
        zero_divisor_work_len,
        is_zero_divisor_in,
        is_zero_divisor_float_in,
        annihilator_in,
        annihilator_float_in,
        two_term_zero_divisor_count,
        two_term_zero_divisor_planes,
        annihilator_angles,
        zero_divisor_from_octonions,
        derivation_matrix,
        derivation_matrix_i64,
        is_derivation,
        is_derivation_i64,
        is_automorphism,
        is_automorphism_i64,
        derivation_basis,
        derivation_basis_i64,
        automorphism_from_triple,
        automorphism_from_triple_i64,
        triality_matrices,
        triality_matrices_i64,
        triality_identity_holds,
        triality_identity_holds_i64,
        derivation_defect,
        automorphism_defect,
        automorphism_from_triple_float,
        exp_derivation
    );
    Ok(())
}
