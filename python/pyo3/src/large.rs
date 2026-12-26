// Copyright (c) 2026 Kevin J. Rice
//! PyO3 bindings for `ricemath_algebras::large` (dimension 2 to 4096).
//! Accepts any sequence or NumPy array; returns a NumPy array when `numpy` is importable, else a list.

use pyo3::prelude::*;
use pyo3::types::PyList;
use ricemath_algebras::large;

use crate::to_py_err;

fn as_vec_i8(obj: &Bound<'_, PyAny>) -> PyResult<Vec<i8>> {
    obj.try_iter()?.map(|item| item?.extract::<i8>()).collect()
}

fn as_vec_f64(obj: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    obj.try_iter()?.map(|item| item?.extract::<f64>()).collect()
}

fn as_vec_f32(obj: &Bound<'_, PyAny>) -> PyResult<Vec<f32>> {
    obj.try_iter()?.map(|item| item?.extract::<f32>()).collect()
}

fn to_out_f64<'py>(py: Python<'py>, data: &[f64]) -> PyResult<Bound<'py, PyAny>> {
    let list = PyList::new(py, data)?;
    if let Ok(np) = py.import("numpy") {
        let dtype = np.getattr("float64")?;
        return np.call_method1("array", (list, dtype));
    }
    Ok(list.into_any())
}

fn to_out_f32<'py>(py: Python<'py>, data: &[f32]) -> PyResult<Bound<'py, PyAny>> {
    let list = PyList::new(py, data)?;
    if let Ok(np) = py.import("numpy") {
        let dtype = np.getattr("float32")?;
        return np.call_method1("array", (list, dtype));
    }
    Ok(list.into_any())
}

fn dim_for(gammas: &[i8]) -> usize {
    if (1..=12).contains(&gammas.len()) {
        1_usize << gammas.len()
    } else {
        1
    }
}

#[pyfunction]
fn large_work_len(n: isize) -> usize {
    usize::try_from(n).map_or(0, large::large_work_len)
}

#[pyfunction]
#[pyo3(pass_module)]
fn mul_large<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av, bv) = (as_vec_i8(gammas)?, as_vec_f64(a)?, as_vec_f64(b)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f64; n];
    let mut work = vec![0.0_f64; large::large_work_len(n)];
    large::mul_large(&g, &av, &bv, &mut out, &mut work).map_err(|e| to_py_err(module, &e))?;
    to_out_f64(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn mul_large_f32<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av, bv) = (as_vec_i8(gammas)?, as_vec_f32(a)?, as_vec_f32(b)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f32; n];
    let mut work = vec![0.0_f32; large::large_work_len(n)];
    large::mul_large(&g, &av, &bv, &mut out, &mut work).map_err(|e| to_py_err(module, &e))?;
    to_out_f32(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn mul_large_fast<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av, bv) = (as_vec_i8(gammas)?, as_vec_f64(a)?, as_vec_f64(b)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f64; n];
    let mut work = vec![0.0_f64; large::large_work_len(n)];
    large::mul_large_fast(&g, &av, &bv, &mut out, &mut work).map_err(|e| to_py_err(module, &e))?;
    to_out_f64(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn mul_large_fast_f32<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av, bv) = (as_vec_i8(gammas)?, as_vec_f32(a)?, as_vec_f32(b)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f32; n];
    let mut work = vec![0.0_f32; large::large_work_len(n)];
    large::mul_large_fast(&g, &av, &bv, &mut out, &mut work).map_err(|e| to_py_err(module, &e))?;
    to_out_f32(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn mul_large_direct<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av, bv) = (as_vec_i8(gammas)?, as_vec_f64(a)?, as_vec_f64(b)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f64; n];
    large::mul_large_direct(&g, &av, &bv, &mut out).map_err(|e| to_py_err(module, &e))?;
    to_out_f64(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn mul_large_direct_f32<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av, bv) = (as_vec_i8(gammas)?, as_vec_f32(a)?, as_vec_f32(b)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f32; n];
    large::mul_large_direct(&g, &av, &bv, &mut out).map_err(|e| to_py_err(module, &e))?;
    to_out_f32(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn conj_large<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av) = (as_vec_i8(gammas)?, as_vec_f64(a)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f64; n];
    large::conj_large(&g, &av, &mut out).map_err(|e| to_py_err(module, &e))?;
    to_out_f64(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn conj_large_f32<'py>(
    module: &Bound<'py, PyModule>,
    gammas: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (g, av) = (as_vec_i8(gammas)?, as_vec_f32(a)?);
    let n = dim_for(&g);
    let mut out = vec![0.0_f32; n];
    large::conj_large(&g, &av, &mut out).map_err(|e| to_py_err(module, &e))?;
    to_out_f32(module.py(), &out)
}

#[pyfunction]
#[pyo3(pass_module)]
fn norm_large(
    module: &Bound<'_, PyModule>,
    gammas: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let (g, av) = (as_vec_i8(gammas)?, as_vec_f64(a)?);
    large::norm_large(&g, &av).map_err(|e| to_py_err(module, &e))
}

#[pyfunction]
#[pyo3(pass_module)]
fn norm_large_f32(
    module: &Bound<'_, PyModule>,
    gammas: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
) -> PyResult<f32> {
    let (g, av) = (as_vec_i8(gammas)?, as_vec_f32(a)?);
    large::norm_large(&g, &av).map_err(|e| to_py_err(module, &e))
}

#[pyfunction]
#[pyo3(pass_module)]
fn large_fast_multiplication_count(
    module: &Bound<'_, PyModule>,
    gammas: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let g = as_vec_i8(gammas)?;
    large::large_fast_multiplication_count(&g).map_err(|e| to_py_err(module, &e))
}

#[pyfunction]
#[pyo3(pass_module)]
fn large_multiplication_count(
    module: &Bound<'_, PyModule>,
    gammas: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let g = as_vec_i8(gammas)?;
    large::large_multiplication_count(&g).map_err(|e| to_py_err(module, &e))
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(large_work_len, m)?)?;
    m.add_function(wrap_pyfunction!(mul_large, m)?)?;
    m.add_function(wrap_pyfunction!(mul_large_f32, m)?)?;
    m.add_function(wrap_pyfunction!(mul_large_fast, m)?)?;
    m.add_function(wrap_pyfunction!(mul_large_fast_f32, m)?)?;
    m.add_function(wrap_pyfunction!(mul_large_direct, m)?)?;
    m.add_function(wrap_pyfunction!(mul_large_direct_f32, m)?)?;
    m.add_function(wrap_pyfunction!(conj_large, m)?)?;
    m.add_function(wrap_pyfunction!(conj_large_f32, m)?)?;
    m.add_function(wrap_pyfunction!(norm_large, m)?)?;
    m.add_function(wrap_pyfunction!(norm_large_f32, m)?)?;
    m.add_function(wrap_pyfunction!(large_fast_multiplication_count, m)?)?;
    m.add_function(wrap_pyfunction!(large_multiplication_count, m)?)?;
    Ok(())
}
