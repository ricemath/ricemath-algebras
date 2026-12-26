// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathalgebras._native_pyo3`: the exception classes of
//! `python/pyrmathalgebras/_errors.py` (same names, bases, fields and status numbers) and the map from
//! a core [`Error`] to the class that the ctypes layer raises for the same C status.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
mod functions;
mod keep;
mod large;
mod oct;

use ricemath_algebras::{Error, Signature, inverse};

/// The full module name; the classes report it in `__module__`.
const MODULE: &str = "pyrmathalgebras._native_pyo3";

/// The C status kinds (the low byte of a status), as in the C header.
const INVALID_INPUT: i32 = 1;
/// The inputs are valid but the result does not exist.
const NO_VALUE: i32 = 2;
/// A pointer argument is null.
const NULL_POINTER: i32 = 3;
/// The library had an internal error (a panic).
const PANIC: i32 = 4;
/// An error kind that this library version does not know.
const UNKNOWN_ERROR: i32 = 5;

/// The names of the status kinds 0 to 5, as `KINDS` of the ctypes layer.
const KINDS: [&str; 6] = [
    "OK",
    "INVALID_INPUT",
    "NO_VALUE",
    "NULL_POINTER",
    "PANIC",
    "UNKNOWN_ERROR",
];

/// The subclasses of `AlgebrasError`: the name and the second base (a builtin), or none.
const SUBCLASSES: [(&str, Option<&str>); 5] = [
    ("InvalidInputError", Some("ValueError")),
    ("NoValueError", Some("ArithmeticError")),
    ("NullPointerError", Some("ValueError")),
    ("PanicError", None),
    ("UnknownError", None),
];

/// The static name of the kind of a status, as `rm_algebras_error_kind_name` of the C library.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The class name that the ctypes function `check` raises for `status`.
fn class_name(status: i32) -> &'static str {
    match status & 255 {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        NULL_POINTER => "NullPointerError",
        PANIC => "PanicError",
        _ => "UnknownError",
    }
}

/// The C status of a core error (no argument position) and the texts of its detail.
fn status_of(e: &Error) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        _ => (UNKNOWN_ERROR, "", "unknown error"),
    }
}

/// Makes a class with `type(name, bases, {"__module__": MODULE})`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    py.import("builtins")?
        .getattr("type")?
        .call1((name, bases, namespace))
}

/// The exception of `status` with the fields of `AlgebrasError`; `position` is the argument
/// position (the high bits of the status), or `None`.
fn exception(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let kind = kind_name(status);
    let message = format!("{kind}: {name}: {reason}");
    let instance = module.getattr(class_name(status))?.call1((message,))?;
    instance.setattr("status", status)?;
    instance.setattr("kind", status & 255)?;
    instance.setattr("kind_name", kind)?;
    instance.setattr("name", name)?;
    instance.setattr("reason", reason)?;
    let high = status >> 8;
    let position = if high == 0 { None } else { Some(high - 1) };
    instance.setattr("position", position)?;
    Ok(PyErr::from_value(instance))
}

/// The Python exception of a core error: the class that the ctypes layer raises for its C status.
/// When the exception cannot be made, the error of the failed lookup or call.
fn to_py_err(module: &Bound<'_, PyModule>, e: &Error) -> PyErr {
    let (status, name, reason) = status_of(e);
    exception(module, status, name, reason).unwrap_or_else(|err| err)
}

/// The class that the ctypes layer raises for `status`.
#[pyfunction]
#[pyo3(pass_module)]
fn error_class<'py>(module: &Bound<'py, PyModule>, status: i32) -> PyResult<Bound<'py, PyAny>> {
    module.getattr(class_name(status))
}

/// Raises the exception of `status` with the detail texts `name` and `reason`.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<()> {
    Err(exception(module, status, name, reason)?)
}

/// Raises the Python exception of a core error of kind `kind`: 1 calls `Signature::new` with a bad
/// gamma (`Error::InvalidInput`), 2 inverts the zero quaternion (`Error::NoValue`).
#[pyfunction]
#[pyo3(pass_module)]
fn raise_core_error(module: &Bound<'_, PyModule>, kind: i32) -> PyResult<()> {
    let result = if kind == INVALID_INPUT {
        Signature::new(&[2]).map(|_| ())
    } else {
        Signature::standard(2).and_then(|sig| inverse(&sig, &[0.0_f64; 4], &mut [0.0_f64; 4]))
    };
    result.map_err(|e| to_py_err(module, &e))
}

/// The module `pyrmathalgebras._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let base = make_class(
        py,
        "AlgebrasError",
        &PyTuple::new(py, [builtins.getattr("Exception")?])?,
    )?;
    m.add("AlgebrasError", &base)?;
    for (name, extra) in SUBCLASSES {
        let bases = match extra {
            Some(other) => PyTuple::new(py, [base.clone(), builtins.getattr(other)?])?,
            None => PyTuple::new(py, [base.clone()])?,
        };
        m.add(name, make_class(py, name, &bases)?)?;
    }
    m.add("KINDS", KINDS.join(" "))?;
    m.add_function(wrap_pyfunction!(error_class, m)?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    functions::register(m)?;
    oct::register(m)?;
    large::register(m)?;
    Ok(())
}
