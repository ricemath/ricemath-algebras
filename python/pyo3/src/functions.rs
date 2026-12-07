// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes package `pyrmalgebras`, grouped by source module, with the
//! same names, parameter names, results and exceptions. The Python side copies the conversions of
//! `python/pyrmalgebras/_functions.py`; the math side copies the C wrappers of `capi/src/lib.rs`
//! (the same core calls, the same C parameter lists for the argument position of a status). Float
//! slices are read through the buffer protocol when the object has a one-dimensional `d` buffer,
//! else item by item as the ctypes layer reads them. The core math runs with the GIL released.

use core::panic::AssertUnwindSafe;

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyIndexError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PySlice, PyTuple};
use ricemath_algebras::{
    Error, MAX_DIM, Signature, cd, division, dual, exp_log, matrix, properties, split_complex,
    split_quaternion,
};

/// The core error names of each C parameter, in C order (the `names!` table of the C library).
type Params = &'static [&'static [&'static str]];

/// The names of the signature parameters `sig` and `sig_len`.
const SIG: &[&str] = &["sig", "gammas"];
/// The names of `a` and `a_len`.
const A: &[&str] = &["a"];
/// The names of `b` and `b_len`.
const B: &[&str] = &["b"];
/// The names of `out` and `out_len`.
const OUT: &[&str] = &["out"];

/// `rm_algebras_basis_product`.
const P_BASIS: Params = &[
    &["gammas"],
    &["gammas"],
    &["i"],
    &["j"],
    &["out_sign"],
    &["out_index"],
];
/// A function of `sig`, `a` and `out`.
const P_A: Params = &[SIG, SIG, A, A, OUT, OUT];
/// A function of `sig`, `a`, `b` and `out`.
const P_AB: Params = &[SIG, SIG, A, A, B, B, OUT, OUT];
/// A function of `sig`, `a`, `b`, `c` and `out`.
const P_ABC: Params = &[SIG, SIG, A, A, B, B, &["c"], &["c"], OUT, OUT];
/// A function of `sig`, `x`, `y`, `z` and `out`.
const P_XYZ: Params = &[
    SIG,
    SIG,
    &["x"],
    &["x"],
    &["y"],
    &["y"],
    &["z"],
    &["z"],
    OUT,
    OUT,
];
/// `rm_algebras_cd_norm`.
const P_NORM: Params = &[SIG, SIG, A, A, OUT];
/// A dual function of `x`.
const P_DUAL: Params = &[&["x"], &["x"], OUT, OUT];
/// `rm_algebras_dual_powf`.
const P_DUAL_P: Params = &[&["x"], &["x"], &["p"], OUT, OUT];
/// `rm_algebras_powf`.
const P_A_P: Params = &[SIG, SIG, A, A, &["p"], OUT, OUT];
/// `rm_algebras_cross7`.
const P_CROSS: Params = &[&["u"], &["v"], OUT];
/// `rm_algebras_two_term_zero_divisors`.
const P_PAIRS: Params = &[SIG, SIG, OUT, OUT, &["out_count"]];
/// `rm_algebras_is_zero_divisor_pair`.
const P_ZD: Params = &[SIG, SIG, A, A, B, B, OUT];
/// A property of the signature.
const P_PROP: Params = &[SIG, SIG, OUT];
/// A function of `z`.
const P_Z: Params = &[&["z"], OUT];
/// A function of `p`.
const P_P: Params = &[&["p"], OUT];
/// A function of `q`.
const P_Q: Params = &[&["q"], OUT];
/// A function of `m`.
const P_M: Params = &[&["m"], OUT];
/// `rm_algebras_split_from_polar`.
const P_POLAR: Params = &[&["rho"], &["phi"], OUT];

/// The C status of a kind and an argument position, as `make_code` of the C library.
fn make_code(kind: i32, position: Option<usize>) -> i32 {
    let p = position.map_or(0, |p| i32::try_from(p).unwrap_or(0).saturating_add(1));
    kind.saturating_add(256_i32.saturating_mul(p))
}

/// The C status and the detail texts of a core error, as `fault_of` of the C library.
fn fault_of(e: &Error, params: Params) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => {
            let position = params.iter().position(|names| names.contains(name));
            (make_code(super::INVALID_INPUT, position), name, reason)
        }
        Error::NoValue { reason } => (super::NO_VALUE, "", reason),
        _ => (super::UNKNOWN_ERROR, "", "unknown error"),
    }
}

/// Runs the core math with the GIL released; a core error or a panic becomes the exception that
/// the ctypes layer raises for the same C status.
fn run<T: Send>(
    module: &Bound<'_, PyModule>,
    params: Params,
    f: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    let outcome = module
        .py()
        .detach(|| std::panic::catch_unwind(AssertUnwindSafe(f)).map_err(|_| ()));
    let (status, name, reason) = match outcome {
        Ok(Ok(value)) => return Ok(value),
        Ok(Err(e)) => fault_of(&e, params),
        Err(()) => (super::PANIC, "", "the library had an internal error"),
    };
    Err(super::exception(module, status, name, reason)?)
}

/// The floats of a slice input: a one-dimensional `d` buffer through the buffer protocol, else
/// each item as a float (as `(c_double * len(value))(*value)` of the ctypes layer).
fn floats(value: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    if let Ok(buffer) = PyBuffer::<f64>::get(value)
        && buffer.dimensions() == 1
        && let Ok(items) = buffer.to_vec(value.py())
    {
        return Ok(items);
    }
    value.len()?;
    value.try_iter()?.map(|item| item?.extract::<f64>()).collect()
}

/// The gamma values of `sig`; a value other than -1, 0 or 1 gives `[2]`, as in the ctypes layer.
fn gammas(sig: &Bound<'_, PyAny>) -> PyResult<Vec<i8>> {
    sig.len()?;
    let items = sig.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    for item in &items {
        let mut allowed = false;
        for k in [-1_i8, 0, 1] {
            allowed = allowed || item.eq(k)?;
        }
        if !allowed {
            return Ok(vec![2]);
        }
    }
    items.iter().map(PyAnyMethods::extract::<i8>).collect()
}

/// A basis index; a value outside `0..64` gives 64, as in the ctypes layer.
fn index(value: &Bound<'_, PyAny>) -> PyResult<usize> {
    if value.ge(0)? && value.lt(MAX_DIM)? {
        value.extract()
    } else {
        Ok(MAX_DIM)
    }
}

/// A fixed array of `N` floats; another length raises the `ValueError` of the ctypes layer.
fn fixed<const N: usize>(name: &str, key: &str, value: &Bound<'_, PyAny>) -> PyResult<[f64; N]> {
    <[f64; N]>::try_from(floats(value)?).map_err(|_| {
        PyValueError::new_err(format!("{name}: {key} must hold exactly {N} coefficients"))
    })
}

/// Writes `out[:] = tuple(items)`, as the ctypes layer does after a success.
fn assign(out: &Bound<'_, PyAny>, items: Vec<f64>) -> PyResult<()> {
    let py = out.py();
    out.set_item(PySlice::full(py), PyTuple::new(py, items)?)
}

/// The low byte of an integer as `i8`, as `c_int8` of ctypes stores it.
fn wrap(value: i64) -> i8 {
    let [low, ..] = value.to_le_bytes();
    i8::from_le_bytes([low])
}

// --- cd ---------------------------------------------------------------------------------------

/// `basis_product(sig, i, j)`: the sign and the index of `e_i e_j`.
#[pyfunction]
#[pyo3(pass_module)]
fn basis_product(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    i: &Bound<'_, PyAny>,
    j: &Bound<'_, PyAny>,
) -> PyResult<(i8, usize)> {
    let g = gammas(sig)?;
    let (i, j) = (index(i)?, index(j)?);
    run(module, P_BASIS, move || {
        cd::basis_product(&Signature::new(&g)?, i, j)
    })
}

/// `norm(sig, a)`: the norm of `a`.
#[pyfunction]
#[pyo3(pass_module)]
fn norm(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>, a: &Bound<'_, PyAny>) -> PyResult<f64> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    run(module, P_NORM, move || {
        cd::norm::<f64>(&Signature::new(&g)?, &a)
    })
}

/// A function `name(sig, inputs..., out)` that writes the core result into `out`.
macro_rules! vec_fn {
    ($name:ident, $f:path, $params:expr, ($($v:ident),*)) => {
        #[doc = concat!("`", stringify!($name), "`: writes the result into `out` (as `", stringify!($f), "`).")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            sig: &Bound<'_, PyAny>,
            $($v: &Bound<'_, PyAny>,)*
            out: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let g = gammas(sig)?;
            $(let $v = floats($v)?;)*
            let mut o = floats(out)?;
            let o = run(module, $params, move || {
                let s = Signature::new(&g)?;
                $f(&s, $($v.as_slice(),)* o.as_mut_slice())?;
                Ok(o)
            })?;
            assign(out, o)
        }
    };
}

vec_fn!(mul, cd::mul::<f64>, P_AB, (a, b));
vec_fn!(conj, cd::conj::<f64>, P_A, (a));

// --- division ---------------------------------------------------------------------------------

vec_fn!(inverse, division::inverse::<f64>, P_A, (a));
vec_fn!(div_right, division::div_right::<f64>, P_AB, (a, b));
vec_fn!(div_left, division::div_left::<f64>, P_AB, (a, b));
vec_fn!(commutator, division::commutator::<f64>, P_AB, (a, b));
vec_fn!(associator, division::associator::<f64>, P_ABC, (a, b, c));
vec_fn!(moufang_left, division::moufang_left::<f64>, P_XYZ, (x, y, z));
vec_fn!(moufang_right, division::moufang_right::<f64>, P_XYZ, (x, y, z));
vec_fn!(moufang_middle, division::moufang_middle::<f64>, P_XYZ, (x, y, z));

// --- dual -------------------------------------------------------------------------------------

/// The two coefficients of `x`, as `dual_call!` of the C library checks them.
fn dual_input(x: &[f64]) -> Result<[f64; 2], Error> {
    <[f64; 2]>::try_from(x).map_err(|_| Error::InvalidInput {
        name: "x",
        reason: "must contain exactly two coefficients",
    })
}

/// A dual function `name(x)` that returns the value and the seeded derivative.
macro_rules! dual_fn {
    ($name:ident, $f:path) => {
        #[doc = concat!("`", stringify!($name), "(x)`: the value and the seeded derivative.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
            let x = floats(x)?;
            let [v, d] = run(module, P_DUAL, move || $f(&dual_input(&x)?))?;
            Ok((v, d))
        }
    };
}

dual_fn!(dual_sin, dual::dual_sin::<f64>);
dual_fn!(dual_cos, dual::dual_cos::<f64>);
dual_fn!(dual_tan, dual::dual_tan::<f64>);
dual_fn!(dual_sinh, dual::dual_sinh::<f64>);
dual_fn!(dual_cosh, dual::dual_cosh::<f64>);
dual_fn!(dual_tanh, dual::dual_tanh::<f64>);
dual_fn!(dual_atan, dual::dual_atan::<f64>);
dual_fn!(dual_sqrt, dual::dual_sqrt::<f64>);
dual_fn!(dual_asin, dual::dual_asin::<f64>);
dual_fn!(dual_acos, dual::dual_acos::<f64>);
dual_fn!(dual_asinh, dual::dual_asinh::<f64>);
dual_fn!(dual_acosh, dual::dual_acosh::<f64>);
dual_fn!(dual_atanh, dual::dual_atanh::<f64>);
dual_fn!(dual_exp_m1, dual::dual_exp_m1::<f64>);
dual_fn!(dual_ln_1p, dual::dual_ln_1p::<f64>);

/// `dual_powf(x, p)`: the value and the seeded derivative of `x^p`.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_powf(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>, p: f64) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL_P, move || {
        dual::dual_powf::<f64>(&dual_input(&x)?, p)
    })?;
    Ok((v, d))
}

// --- exp_log ----------------------------------------------------------------------------------

/// The element call of the C library: the core writes a work buffer, and only the first
/// `sig.dim()` values go to `out`; the other values of `out` stay.
fn element(
    g: &[i8],
    mut o: Vec<f64>,
    f: impl FnOnce(&Signature, &mut [f64]) -> Result<(), Error>,
) -> Result<Vec<f64>, Error> {
    let sig = Signature::new(g)?;
    let mut work = vec![0.0; o.len().min(MAX_DIM)];
    f(&sig, &mut work)?;
    let n = sig.dim();
    let capacity = Error::NoValue {
        reason: "output capacity",
    };
    let done = work.get(..n).ok_or(capacity.clone())?;
    o.get_mut(..n).ok_or(capacity)?.copy_from_slice(done);
    Ok(o)
}

/// An element function `name(sig, a, out)`.
macro_rules! element_fn {
    ($name:ident, $f:path) => {
        #[doc = concat!("`", stringify!($name), "(sig, a, out)`: writes the first `dim` values of `out`.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            sig: &Bound<'_, PyAny>,
            a: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let g = gammas(sig)?;
            let a = floats(a)?;
            let o = floats(out)?;
            let o = run(module, P_A, move || element(&g, o, |s, w| $f(s, &a, w)))?;
            assign(out, o)
        }
    };
}

element_fn!(exp, exp_log::exp::<f64>);
element_fn!(ln, exp_log::ln::<f64>);
element_fn!(sin, exp_log::sin::<f64>);
element_fn!(cos, exp_log::cos::<f64>);
element_fn!(sinh, exp_log::sinh::<f64>);
element_fn!(cosh, exp_log::cosh::<f64>);

/// `powf(sig, a, p, out)`: writes the first `dim` values of `a^p` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn powf(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    p: f64,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A_P, move || {
        element(&g, o, |s, w| exp_log::powf::<f64>(s, &a, p, w))
    })?;
    assign(out, o)
}

// --- matrix -----------------------------------------------------------------------------------

vec_fn!(left_mul_matrix, matrix::left_mul_matrix::<f64>, P_A, (a));
vec_fn!(right_mul_matrix, matrix::right_mul_matrix::<f64>, P_A, (a));

/// `cross7(u, v)`: the seven-dimensional cross product.
#[pyfunction]
#[pyo3(pass_module)]
fn cross7<'py>(
    module: &Bound<'py, PyModule>,
    u: &Bound<'py, PyAny>,
    v: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let u = fixed::<7>("cross7", "u", u)?;
    let v = fixed::<7>("cross7", "v", v)?;
    let value = run(module, P_CROSS, move || matrix::cross7::<f64>(&u, &v))?;
    PyTuple::new(module.py(), value)
}

/// `two_term_zero_divisors(sig, out)`: writes the pairs into `out` and returns the total count.
#[pyfunction]
#[pyo3(pass_module)]
fn two_term_zero_divisors(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let py = module.py();
    let g = gammas(sig)?;
    out.len()?;
    let mut pairs = Vec::new();
    for pair in out.try_iter()? {
        let items = pair?.try_iter()?.collect::<PyResult<Vec<_>>>()?;
        if items.len() > 6 {
            return Err(PyIndexError::new_err("too many initializers"));
        }
        let mut row = [0_i8; 6];
        for (slot, item) in row.iter_mut().zip(&items) {
            *slot = wrap(item.extract::<i64>()?);
        }
        pairs.push(row);
    }
    let (pairs, count) = run(module, P_PAIRS, move || {
        let count = matrix::two_term_zero_divisors(&Signature::new(&g)?, &mut pairs);
        Ok((pairs, count))
    })?;
    let rows = pairs
        .iter()
        .map(|row| PyTuple::new(py, row))
        .collect::<PyResult<Vec<_>>>()?;
    out.set_item(PySlice::full(py), rows)?;
    Ok(count)
}

/// `is_zero_divisor_pair(sig, a, b)`: whether `a b = 0` for nonzero `a` and `b`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_zero_divisor_pair(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    let g = gammas(sig)?;
    let (a, b) = (floats(a)?, floats(b)?);
    run(module, P_ZD, move || {
        matrix::is_zero_divisor_pair::<f64>(&Signature::new(&g)?, &a, &b)
    })
}

// --- properties -------------------------------------------------------------------------------

/// A property `name(sig)` of the algebra of a signature.
macro_rules! property_fn {
    ($name:ident) => {
        #[doc = concat!("`", stringify!($name), "(sig)`: the property of the algebra of `sig`.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>) -> PyResult<bool> {
            let g = gammas(sig)?;
            run(module, P_PROP, move || Ok(properties::$name(&Signature::new(&g)?)))
        }
    };
}

property_fn!(is_commutative);
property_fn!(is_associative);
property_fn!(is_alternative);
property_fn!(is_flexible);
property_fn!(is_composition);

// --- split_complex and split_quaternion -------------------------------------------------------

/// A function `name(arg)` of a fixed array of `N` floats to a tuple of `N` floats.
macro_rules! array_fn {
    ($name:ident, $f:path, $n:literal, $arg:ident, $params:expr) => {
        #[doc = concat!("`", stringify!($name), "(", stringify!($arg), ")`: a tuple of ", stringify!($n), " floats.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            $arg: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyTuple>> {
            let x = fixed::<$n>(stringify!($name), stringify!($arg), $arg)?;
            let value = run(module, $params, move || $f(&x))?;
            PyTuple::new(module.py(), value)
        }
    };
}

array_fn!(split_polar, split_complex::split_polar::<f64>, 2, z, P_Z);
array_fn!(to_null_basis, split_complex::to_null_basis::<f64>, 2, z, P_Z);
array_fn!(from_null_basis, split_complex::from_null_basis::<f64>, 2, p, P_P);
array_fn!(split_sqrt, split_complex::split_sqrt::<f64>, 2, z, P_Z);
array_fn!(split_sin, split_complex::split_sin::<f64>, 2, z, P_Z);
array_fn!(split_cos, split_complex::split_cos::<f64>, 2, z, P_Z);
array_fn!(
    split_quaternion_to_matrix,
    split_quaternion::split_quaternion_to_matrix::<f64>,
    4,
    q,
    P_Q
);
array_fn!(
    split_quaternion_from_matrix,
    split_quaternion::split_quaternion_from_matrix::<f64>,
    4,
    m,
    P_M
);

/// `split_from_polar(rho, phi)`: the split-complex number of a hyperbolic polar form.
#[pyfunction]
#[pyo3(pass_module)]
fn split_from_polar<'py>(
    module: &Bound<'py, PyModule>,
    rho: f64,
    phi: f64,
) -> PyResult<Bound<'py, PyTuple>> {
    let value = run(module, P_POLAR, move || {
        split_complex::split_from_polar::<f64>(rho, phi)
    })?;
    PyTuple::new(module.py(), value)
}

/// `split_quaternion_kind(q)`: the kind code of a split quaternion.
#[pyfunction]
#[pyo3(pass_module)]
fn split_quaternion_kind(module: &Bound<'_, PyModule>, q: &Bound<'_, PyAny>) -> PyResult<i8> {
    let q = fixed::<4>("split_quaternion_kind", "q", q)?;
    run(module, P_Q, move || {
        split_quaternion::split_quaternion_kind::<f64>(&q)
    })
}

/// Adds the listed functions to the module.
macro_rules! add {
    ($m:ident, $($name:ident),* $(,)?) => {
        $($m.add_function(wrap_pyfunction!($name, $m)?)?;)*
    };
}

/// Adds every public function of the ctypes package to the module `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(m, basis_product, mul, conj, norm);
    add!(m, inverse, div_right, div_left, commutator, associator);
    add!(m, moufang_left, moufang_right, moufang_middle);
    add!(m, dual_sin, dual_cos, dual_tan, dual_sinh, dual_cosh, dual_tanh, dual_atan);
    add!(m, dual_sqrt, dual_powf, dual_asin, dual_acos, dual_asinh, dual_acosh);
    add!(m, dual_atanh, dual_exp_m1, dual_ln_1p);
    add!(m, exp, ln, powf, sin, cos, sinh, cosh);
    add!(m, left_mul_matrix, right_mul_matrix, cross7, two_term_zero_divisors);
    add!(m, is_zero_divisor_pair, is_commutative, is_associative, is_alternative);
    add!(m, is_flexible, is_composition);
    add!(m, split_polar, to_null_basis, from_null_basis, split_sqrt, split_sin, split_cos);
    add!(m, split_from_polar, split_quaternion_to_matrix, split_quaternion_from_matrix);
    add!(m, split_quaternion_kind);
    Ok(())
}
