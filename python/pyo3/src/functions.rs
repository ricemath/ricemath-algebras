// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes package `pyrmathalgebras`, grouped by source module, with the
//! same names, parameter names, results and exceptions. The Python side copies the conversions of
//! `python/pyrmathalgebras/_functions.py`; the math side copies the C wrappers of `capi/src/lib.rs`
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
pub(crate) type Params = &'static [&'static [&'static str]];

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
pub(crate) fn run<T: Send>(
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
    value
        .try_iter()?
        .map(|item| item?.extract::<f64>())
        .collect()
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
fn norm(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    run(module, P_NORM, move || {
        cd::norm::<f64>(&Signature::new(&g)?, &a)
    })
}

/// `mul(sig, a, b, out)`: writes the result of `cd::mul::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn mul(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let b = floats(b)?;
    let mut o = floats(out)?;
    let o = run(module, P_AB, move || {
        cd::mul::<f64>(&Signature::new(&g)?, &a, &b, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `conj(sig, a, out)`: writes the result of `cd::conj::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn conj(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let mut o = floats(out)?;
    let o = run(module, P_A, move || {
        cd::conj::<f64>(&Signature::new(&g)?, &a, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}

// --- division ---------------------------------------------------------------------------------

/// `inverse(sig, a, out)`: writes the result of `division::inverse::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn inverse(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let mut o = floats(out)?;
    let o = run(module, P_A, move || {
        division::inverse::<f64>(&Signature::new(&g)?, &a, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `div_right(sig, a, b, out)`: writes the result of `division::div_right::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn div_right(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let b = floats(b)?;
    let mut o = floats(out)?;
    let o = run(module, P_AB, move || {
        division::div_right::<f64>(&Signature::new(&g)?, &a, &b, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `div_left(sig, a, b, out)`: writes the result of `division::div_left::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn div_left(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let b = floats(b)?;
    let mut o = floats(out)?;
    let o = run(module, P_AB, move || {
        division::div_left::<f64>(&Signature::new(&g)?, &a, &b, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `commutator(sig, a, b, out)`: writes the result of `division::commutator::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn commutator(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let b = floats(b)?;
    let mut o = floats(out)?;
    let o = run(module, P_AB, move || {
        division::commutator::<f64>(&Signature::new(&g)?, &a, &b, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `associator(sig, a, b, c, out)`: writes the result of `division::associator::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn associator(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    c: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let b = floats(b)?;
    let c = floats(c)?;
    let mut o = floats(out)?;
    let o = run(module, P_ABC, move || {
        division::associator::<f64>(&Signature::new(&g)?, &a, &b, &c, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `moufang_left(sig, x, y, z, out)`: writes the result of `division::moufang_left::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn moufang_left(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    z: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let x = floats(x)?;
    let y = floats(y)?;
    let z = floats(z)?;
    let mut o = floats(out)?;
    let o = run(module, P_XYZ, move || {
        division::moufang_left::<f64>(&Signature::new(&g)?, &x, &y, &z, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `moufang_right(sig, x, y, z, out)`: writes the result of `division::moufang_right::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn moufang_right(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    z: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let x = floats(x)?;
    let y = floats(y)?;
    let z = floats(z)?;
    let mut o = floats(out)?;
    let o = run(module, P_XYZ, move || {
        division::moufang_right::<f64>(&Signature::new(&g)?, &x, &y, &z, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `moufang_middle(sig, x, y, z, out)`: writes the result of `division::moufang_middle::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn moufang_middle(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    z: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let x = floats(x)?;
    let y = floats(y)?;
    let z = floats(z)?;
    let mut o = floats(out)?;
    let o = run(module, P_XYZ, move || {
        division::moufang_middle::<f64>(&Signature::new(&g)?, &x, &y, &z, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}

// --- dual -------------------------------------------------------------------------------------

/// The two coefficients of `x`, as `dual_call!` of the C library checks them.
fn dual_input(x: &[f64]) -> Result<[f64; 2], Error> {
    <[f64; 2]>::try_from(x).map_err(|_| Error::InvalidInput {
        name: "x",
        reason: "must contain exactly two coefficients",
    })
}

/// `dual_sin(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_sin(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_sin::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_cos(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_cos(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_cos::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_tan(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_tan(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_tan::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_sinh(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_sinh(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_sinh::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_cosh(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_cosh(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_cosh::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_tanh(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_tanh(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_tanh::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_atan(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_atan(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_atan::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_sqrt(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_sqrt(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_sqrt::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_asin(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_asin(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_asin::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_acos(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_acos(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_acos::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_asinh(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_asinh(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_asinh::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_acosh(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_acosh(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_acosh::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_atanh(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_atanh(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_atanh::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_exp_m1(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_exp_m1(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_exp_m1::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}
/// `dual_ln_1p(x)`: the value and the seeded derivative.
#[pyfunction]
#[pyo3(pass_module)]
fn dual_ln_1p(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(f64, f64)> {
    let x = floats(x)?;
    let [v, d] = run(module, P_DUAL, move || {
        dual::dual_ln_1p::<f64>(&dual_input(&x)?)
    })?;
    Ok((v, d))
}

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
    let done = work.get(..n).ok_or(capacity)?;
    o.get_mut(..n).ok_or(capacity)?.copy_from_slice(done);
    Ok(o)
}

/// `exp(sig, a, out)`: writes the first `dim` values of the result into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn exp(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A, move || {
        element(&g, o, |s, w| exp_log::exp::<f64>(s, &a, w))
    })?;
    assign(out, o)
}
/// `ln(sig, a, out)`: writes the first `dim` values of the result into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn ln(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A, move || {
        element(&g, o, |s, w| exp_log::ln::<f64>(s, &a, w))
    })?;
    assign(out, o)
}
/// `sin(sig, a, out)`: writes the first `dim` values of the result into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn sin(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A, move || {
        element(&g, o, |s, w| exp_log::sin::<f64>(s, &a, w))
    })?;
    assign(out, o)
}
/// `cos(sig, a, out)`: writes the first `dim` values of the result into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn cos(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A, move || {
        element(&g, o, |s, w| exp_log::cos::<f64>(s, &a, w))
    })?;
    assign(out, o)
}
/// `sinh(sig, a, out)`: writes the first `dim` values of the result into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn sinh(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A, move || {
        element(&g, o, |s, w| exp_log::sinh::<f64>(s, &a, w))
    })?;
    assign(out, o)
}
/// `cosh(sig, a, out)`: writes the first `dim` values of the result into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn cosh(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let o = floats(out)?;
    let o = run(module, P_A, move || {
        element(&g, o, |s, w| exp_log::cosh::<f64>(s, &a, w))
    })?;
    assign(out, o)
}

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

/// `left_mul_matrix(sig, a, out)`: writes the result of `matrix::left_mul_matrix::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn left_mul_matrix(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let mut o = floats(out)?;
    let o = run(module, P_A, move || {
        matrix::left_mul_matrix::<f64>(&Signature::new(&g)?, &a, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}
/// `right_mul_matrix(sig, a, out)`: writes the result of `matrix::right_mul_matrix::<f64>` into `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn right_mul_matrix(
    module: &Bound<'_, PyModule>,
    sig: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let g = gammas(sig)?;
    let a = floats(a)?;
    let mut o = floats(out)?;
    let o = run(module, P_A, move || {
        matrix::right_mul_matrix::<f64>(&Signature::new(&g)?, &a, &mut o)?;
        Ok(o)
    })?;
    assign(out, o)
}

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

/// `is_commutative(sig)`: the property of the algebra of `sig`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_commutative(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>) -> PyResult<bool> {
    let g = gammas(sig)?;
    run(module, P_PROP, move || {
        Ok(properties::is_commutative(&Signature::new(&g)?))
    })
}
/// `is_associative(sig)`: the property of the algebra of `sig`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_associative(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>) -> PyResult<bool> {
    let g = gammas(sig)?;
    run(module, P_PROP, move || {
        Ok(properties::is_associative(&Signature::new(&g)?))
    })
}
/// `is_alternative(sig)`: the property of the algebra of `sig`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_alternative(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>) -> PyResult<bool> {
    let g = gammas(sig)?;
    run(module, P_PROP, move || {
        Ok(properties::is_alternative(&Signature::new(&g)?))
    })
}
/// `is_flexible(sig)`: the property of the algebra of `sig`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_flexible(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>) -> PyResult<bool> {
    let g = gammas(sig)?;
    run(module, P_PROP, move || {
        Ok(properties::is_flexible(&Signature::new(&g)?))
    })
}
/// `is_composition(sig)`: the property of the algebra of `sig`.
#[pyfunction]
#[pyo3(pass_module)]
fn is_composition(module: &Bound<'_, PyModule>, sig: &Bound<'_, PyAny>) -> PyResult<bool> {
    let g = gammas(sig)?;
    run(module, P_PROP, move || {
        Ok(properties::is_composition(&Signature::new(&g)?))
    })
}

// --- split_complex and split_quaternion -------------------------------------------------------

/// `split_polar(z)`: a tuple of 2 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn split_polar<'py>(
    module: &Bound<'py, PyModule>,
    z: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<2>("split_polar", "z", z)?;
    let value = run(module, P_Z, move || split_complex::split_polar::<f64>(&x))?;
    PyTuple::new(module.py(), value)
}
/// `to_null_basis(z)`: a tuple of 2 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn to_null_basis<'py>(
    module: &Bound<'py, PyModule>,
    z: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<2>("to_null_basis", "z", z)?;
    let value = run(module, P_Z, move || split_complex::to_null_basis::<f64>(&x))?;
    PyTuple::new(module.py(), value)
}
/// `from_null_basis(p)`: a tuple of 2 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn from_null_basis<'py>(
    module: &Bound<'py, PyModule>,
    p: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<2>("from_null_basis", "p", p)?;
    let value = run(module, P_P, move || {
        split_complex::from_null_basis::<f64>(&x)
    })?;
    PyTuple::new(module.py(), value)
}
/// `split_sqrt(z)`: a tuple of 2 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn split_sqrt<'py>(
    module: &Bound<'py, PyModule>,
    z: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<2>("split_sqrt", "z", z)?;
    let value = run(module, P_Z, move || split_complex::split_sqrt::<f64>(&x))?;
    PyTuple::new(module.py(), value)
}
/// `split_sin(z)`: a tuple of 2 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn split_sin<'py>(
    module: &Bound<'py, PyModule>,
    z: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<2>("split_sin", "z", z)?;
    let value = run(module, P_Z, move || split_complex::split_sin::<f64>(&x))?;
    PyTuple::new(module.py(), value)
}
/// `split_cos(z)`: a tuple of 2 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn split_cos<'py>(
    module: &Bound<'py, PyModule>,
    z: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<2>("split_cos", "z", z)?;
    let value = run(module, P_Z, move || split_complex::split_cos::<f64>(&x))?;
    PyTuple::new(module.py(), value)
}
/// `split_quaternion_to_matrix(q)`: a tuple of 4 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn split_quaternion_to_matrix<'py>(
    module: &Bound<'py, PyModule>,
    q: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<4>("split_quaternion_to_matrix", "q", q)?;
    let value = run(module, P_Q, move || {
        split_quaternion::split_quaternion_to_matrix::<f64>(&x)
    })?;
    PyTuple::new(module.py(), value)
}
/// `split_quaternion_from_matrix(m)`: a tuple of 4 floats.
#[pyfunction]
#[pyo3(pass_module)]
fn split_quaternion_from_matrix<'py>(
    module: &Bound<'py, PyModule>,
    m: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyTuple>> {
    let x = fixed::<4>("split_quaternion_from_matrix", "m", m)?;
    let value = run(module, P_M, move || {
        split_quaternion::split_quaternion_from_matrix::<f64>(&x)
    })?;
    PyTuple::new(module.py(), value)
}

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
pub(crate) use add;

/// Adds every public function of the ctypes package to the module `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(m, basis_product, mul, conj, norm);
    add!(m, inverse, div_right, div_left, commutator, associator);
    add!(m, moufang_left, moufang_right, moufang_middle);
    add!(
        m, dual_sin, dual_cos, dual_tan, dual_sinh, dual_cosh, dual_tanh, dual_atan
    );
    add!(
        m, dual_sqrt, dual_powf, dual_asin, dual_acos, dual_asinh, dual_acosh
    );
    add!(m, dual_atanh, dual_exp_m1, dual_ln_1p);
    add!(m, exp, ln, powf, sin, cos, sinh, cosh);
    add!(
        m,
        left_mul_matrix,
        right_mul_matrix,
        cross7,
        two_term_zero_divisors
    );
    add!(
        m,
        is_zero_divisor_pair,
        is_commutative,
        is_associative,
        is_alternative
    );
    add!(m, is_flexible, is_composition);
    add!(
        m,
        split_polar,
        to_null_basis,
        from_null_basis,
        split_sqrt,
        split_sin,
        split_cos
    );
    add!(
        m,
        split_from_polar,
        split_quaternion_to_matrix,
        split_quaternion_from_matrix
    );
    add!(m, split_quaternion_kind);
    Ok(())
}
