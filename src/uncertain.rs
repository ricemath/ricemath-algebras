//! Forms with a standard deviation for functions of the structure modules (first order, independent inputs).
//!
//! ```text
//! pub fn split_from_polar_u(rho, phi) -> Result<[Uncertain<f64>; 2], UError>
//! pub fn dual_powf_u(x: &[Measured<f64>; 2], p) -> Result<[Uncertain<f64>; 2], UError>
//! pub fn from_axis_angle_u(axis: &[Measured<f64>; 3], angle) -> Result<[Uncertain<f64>; 4], UError>
//! pub fn slerp_u(a: &[Measured<f64>; 4], b: &[Measured<f64>; 4], t) -> Result<[Uncertain<f64>; 4], UError>
//! ```
//!
//! Method: the rule `s^2 = sum (df/dx_i s_i)^2` for independent inputs. The slopes are central
//! differences that are accepted only if both sides and two step widths agree (see the private
//! module `numeric_slope`). The value of each result is the result of the plain function, bit for
//! bit. A result with no single finite slope is an error, never a wrong number. The components of
//! one result are not independent; only the standard deviation of each one is given.
//!
//! `automorphism_from_triple_float` has no form: `uncertain: matrix result, one number for each
//! element without the correlations is misleading` (see `docs/number-forms-reasons.tsv`).
//!
//! Citation: first-order propagation of uncertainty; read: none; locator: missing.

use crate::numeric_slope::std_devs;
use crate::{Error, Scalar, dual, large, rotation, split_complex};
use num_core::measured::{Measured, Uncertain, UncertainError};

/// The error of a `_u` form: the plain function failed, or the propagation failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UError {
    /// The plain function gave this error at the values.
    Plain(Error),
    /// A standard deviation was bad, or a result has no single finite slope.
    Uncertain(UncertainError),
}

impl From<Error> for UError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

impl From<UncertainError> for UError {
    fn from(e: UncertainError) -> Self {
        Self::Uncertain(e)
    }
}

/// Splits measured inputs into values and standard deviations.
fn parts<const N: usize>(m: &[Measured<f64>; N]) -> ([f64; N], [f64; N]) {
    (m.map(|v| v.value()), m.map(|v| v.std_dev()))
}

/// Joins the plain values, the standard deviations and the warning.
fn join<const M: usize, const N: usize>(
    f: impl Fn(&[f64; N]) -> Option<[f64; M]>,
    plain: [f64; M],
    names: &[&'static str; N],
    x: &[f64; N],
    u: &[f64; N],
) -> Result<[Uncertain<f64>; M], UError> {
    let (s, warning) = std_devs(f, names, x, u)?;
    let mut k = 0;
    Ok(plain.map(|value| {
        let std_dev = s.get(k).copied().unwrap_or(0.0);
        k += 1;
        Uncertain {
            value,
            std_dev,
            warning,
        }
    }))
}

/// Split-complex number from radius and rapidity, with standard deviations.
///
/// Returns `[rho cosh(phi), rho sinh(phi)]` as [`split_complex::split_from_polar`] does.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#split_from_polar_u`
///
/// # See also
///
/// [`split_complex::split_from_polar`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::split_from_polar_u;
/// use num_core::measured::Measured;
/// let r = split_from_polar_u(Measured::new(2.0, 0.01)?, Measured::new(0.5, 0.01)?)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn split_from_polar_u(
    rho: Measured<f64>,
    phi: Measured<f64>,
) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = split_complex::split_from_polar(rho.value(), phi.value())?;
    let (x, u) = parts(&[rho, phi]);
    let f = |v: &[f64; 2]| split_complex::split_from_polar(v[0], v[1]).ok();
    join(f, plain, &["rho", "phi"], &x, &u)
}

/// Dual number power `x^p` with standard deviations for `x[0]`, `x[1]` and `p`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_powf_u`
///
/// # See also
///
/// [`dual::dual_powf`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_powf_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(2.0, 0.01)?, Measured::exact(1.0)];
/// let r = dual_powf_u(&x, Measured::exact(3.0))?;
/// assert!((r[0].std_dev - 0.12).abs() < 1e-6);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_powf_u(
    x: &[Measured<f64>; 2],
    p: Measured<f64>,
) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_powf(&[x[0].value(), x[1].value()], p.value())?;
    let (v, u) = parts(&[x[0], x[1], p]);
    let f = |v: &[f64; 3]| dual::dual_powf(&[v[0], v[1]], v[2]).ok();
    join(f, plain, &["x0", "x1", "p"], &v, &u)
}

/// Unit quaternion of a rotation about an axis, with standard deviations.
///
/// The axis is normalized by the plain function; its three inputs vary one at a time.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#from_axis_angle_u`
///
/// # See also
///
/// [`rotation::from_axis_angle`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::from_axis_angle_u;
/// use num_core::measured::Measured;
/// let axis = [Measured::exact(0.0), Measured::exact(0.0), Measured::exact(1.0)];
/// let q = from_axis_angle_u(&axis, Measured::new(1.0, 0.01)?)?;
/// assert!(q[3].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn from_axis_angle_u(
    axis: &[Measured<f64>; 3],
    angle: Measured<f64>,
) -> Result<[Uncertain<f64>; 4], UError> {
    let plain = rotation::from_axis_angle(
        &[axis[0].value(), axis[1].value(), axis[2].value()],
        angle.value(),
    )?;
    let (x, u) = parts(&[axis[0], axis[1], axis[2], angle]);
    let f = |v: &[f64; 4]| rotation::from_axis_angle(&[v[0], v[1], v[2]], v[3]).ok();
    join(f, plain, &["axis0", "axis1", "axis2", "angle"], &x, &u)
}

/// Spherical interpolation of two rotations at `t`, with standard deviations.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#slerp_u`
///
/// # See also
///
/// [`rotation::slerp`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined (for example
/// when the two rotations are opposite).
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::slerp_u;
/// use num_core::measured::Measured;
/// let a = [1.0, 0.0, 0.0, 0.0].map(Measured::exact);
/// let b = [0.0, 0.0, 0.0, 1.0].map(Measured::exact);
/// let q = slerp_u(&a, &b, Measured::new(0.5, 0.01)?)?;
/// assert!(q[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn slerp_u(
    a: &[Measured<f64>; 4],
    b: &[Measured<f64>; 4],
    t: Measured<f64>,
) -> Result<[Uncertain<f64>; 4], UError> {
    let plain = rotation::slerp(&a.map(|m| m.value()), &b.map(|m| m.value()), t.value())?;
    let all = [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], t];
    let (x, u) = parts(&all);
    let f = |v: &[f64; 9]| {
        rotation::slerp(&[v[0], v[1], v[2], v[3]], &[v[4], v[5], v[6], v[7]], v[8]).ok()
    };
    let names = ["a0", "a1", "a2", "a3", "b0", "b1", "b2", "b3", "t"];
    join(f, plain, &names, &x, &u)
}

/// Dual number `dual_sin` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_sin_u`
///
/// # See also
///
/// [`dual::dual_sin`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_sin_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_sin_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_sin_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_sin(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_sin(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_cos` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_cos_u`
///
/// # See also
///
/// [`dual::dual_cos`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_cos_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_cos_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_cos_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_cos(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_cos(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_sinh` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_sinh_u`
///
/// # See also
///
/// [`dual::dual_sinh`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_sinh_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_sinh_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_sinh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_sinh(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_sinh(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_cosh` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_cosh_u`
///
/// # See also
///
/// [`dual::dual_cosh`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_cosh_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_cosh_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_cosh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_cosh(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_cosh(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_atan` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_atan_u`
///
/// # See also
///
/// [`dual::dual_atan`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_atan_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_atan_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_atan_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_atan(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_atan(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_sqrt` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_sqrt_u`
///
/// # See also
///
/// [`dual::dual_sqrt`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_sqrt_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(2.0, 0.01)?, Measured::exact(1.0)];
/// let r = dual_sqrt_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_sqrt_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_sqrt(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_sqrt(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_asin` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_asin_u`
///
/// # See also
///
/// [`dual::dual_asin`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_asin_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_asin_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_asin_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_asin(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_asin(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_acos` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_acos_u`
///
/// # See also
///
/// [`dual::dual_acos`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_acos_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_acos_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_acos_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_acos(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_acos(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_asinh` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_asinh_u`
///
/// # See also
///
/// [`dual::dual_asinh`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_asinh_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_asinh_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_asinh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_asinh(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_asinh(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_acosh` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_acosh_u`
///
/// # See also
///
/// [`dual::dual_acosh`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_acosh_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(2.0, 0.01)?, Measured::exact(1.0)];
/// let r = dual_acosh_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_acosh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_acosh(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_acosh(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_atanh` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_atanh_u`
///
/// # See also
///
/// [`dual::dual_atanh`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_atanh_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_atanh_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_atanh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_atanh(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_atanh(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_exp_m1` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_exp_m1_u`
///
/// # See also
///
/// [`dual::dual_exp_m1`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_exp_m1_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_exp_m1_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_exp_m1_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_exp_m1(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_exp_m1(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Dual number `dual_ln_1p` with standard deviations for both components of `x`.
///
/// # Usage
///
/// Pass each real input as a `Measured<f64>`; use `Measured::exact` for an input without error.
///
/// # Precision
///
/// Precision: values match the plain function bit for bit; standard deviations use
/// first-order propagation with checked central differences for independent inputs.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_ln_1p_u`
///
/// # See also
///
/// [`dual::dual_ln_1p`], the plain function.
///
/// # Errors
///
/// The errors of the plain function; `Uncertain` when a slope is not defined.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_ln_1p_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::exact(1.0)];
/// let r = dual_ln_1p_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_ln_1p_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let plain = dual::dual_ln_1p(&[x[0].value(), x[1].value()])?;
    let (v, u) = parts(&[x[0], x[1]]);
    let f = |v: &[f64; 2]| dual::dual_ln_1p(v).ok();
    join(f, plain, &["x0", "x1"], &v, &u)
}

/// Conjugate of a Cayley-Dickson element with standard deviations.
///
/// The map is linear: the value is the result of [`crate::cd::conj`] and each standard deviation is the
/// input standard deviation of the same coefficient.
///
/// Precision: the linear map preserves the plain result bit for bit and copies
/// standard deviations exactly.
///
/// # Usage
///
/// Pass each coefficient as a `Measured<f64>`; `out` has `sig.dim()` places.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#conj_u`
///
/// # See also
///
/// [`crate::cd::conj`], the plain function.
///
/// # Errors
///
/// The errors of the plain function for the sizes of `a` and `out`.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::conj_u;
/// use ricemath_algebras::Signature;
/// use num_core::measured::{Measured, Uncertain};
/// let a = [Measured::new(2.0, 0.1)?, Measured::new(0.5, 0.2)?];
/// let mut out = [Uncertain { value: 0.0, std_dev: 0.0, warning: None }; 2];
/// conj_u(&Signature::COMPLEX, &a, &mut out)?;
/// assert_eq!(out[1].value, -0.5);
/// assert_eq!(out[1].std_dev, 0.2);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn conj_u(
    sig: &crate::Signature,
    a: &[Measured<f64>],
    out: &mut [Uncertain<f64>],
) -> Result<(), UError> {
    // Same checks as `cd::conj`, made here so that no buffer is needed.
    if a.len() != sig.dim() {
        return Err(crate::error::invalid(
            "a",
            "the length must be the dimension of the signature",
        )
        .into());
    }
    if a.iter().any(|m| !m.value().is_finite()) {
        return Err(crate::error::invalid("a", "a coefficient is NaN or infinite").into());
    }
    if out.len() < a.len() {
        return Err(crate::error::invalid(
            "out",
            "must hold at least the dimension of the signature",
        )
        .into());
    }
    for (i, (o, m)) in out.iter_mut().zip(a).enumerate() {
        *o = Uncertain {
            value: if i == 0 { m.value() } else { -m.value() },
            std_dev: m.std_dev(),
            warning: None,
        };
    }
    Ok(())
}

/// Combines the analytic first and second derivatives of a dual function.
fn dual_analytic(
    x: &[Measured<f64>; 2],
    plain: [f64; 2],
    d: f64,
    second_sign: f64,
) -> Result<[Uncertain<f64>; 2], UError> {
    let [a, b] = *x;
    let mul = |a: f64, b: f64| crate::error::fit(a.checked_mul(b));
    let first = mul(d, a.std_dev())?;
    // f'' = +/-2 f f'. Multiply by the input uncertainty before the other factors.
    let second = if a.std_dev() > 0.0 && b.value().abs() > 0.0 {
        mul(mul(mul(first, plain[0])?, b.value())?, second_sign)?
    } else {
        0.0
    };
    let other = mul(d, b.std_dev())?;
    let sigma = libm::hypot(second, other);
    if !sigma.is_finite() {
        return Err(
            crate::error::no_value("the propagated standard deviation is not finite").into(),
        );
    }
    Ok([
        Uncertain {
            value: plain[0],
            std_dev: first.abs(),
            warning: None,
        },
        Uncertain {
            value: plain[1],
            std_dev: sigma,
            warning: None,
        },
    ])
}

/// Dual `dual_tan` with the standard deviation of each coefficient.
///
/// # Usage
///
/// Pass independent measured coefficients, or `Measured::exact` for an exact coefficient.
///
/// # Precision
///
/// Precision: the values match [`dual::dual_tan`] bit for bit. The standard deviations
/// use the analytic first-order rule, including the second derivative for the dual coefficient.
/// Result coefficients can be correlated; this form reports their marginal standard deviations.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_tan_u`
///
/// # See also
///
/// [`dual::dual_tan`], the plain function.
///
/// # Errors
///
/// The plain function's errors, or `NoValue` when propagation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_tan_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::new(1.0, 0.02)?];
/// let r = dual_tan_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_tan_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let [a, b] = *x;
    let plain = dual::dual_tan(&[a.value(), b.value()])?;
    let [_, d] = dual::dual_tan(&[a.value(), 1.0])?;
    dual_analytic(x, plain, d, 2.0)
}

/// Dual `dual_tanh` with the standard deviation of each coefficient.
///
/// # Usage
///
/// Pass independent measured coefficients, or `Measured::exact` for an exact coefficient.
///
/// # Precision
///
/// Precision: the values match [`dual::dual_tanh`] bit for bit. The standard deviations
/// use the analytic first-order rule, including the second derivative for the dual coefficient.
/// Result coefficients can be correlated; this form reports their marginal standard deviations.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#dual_tanh_u`
///
/// # See also
///
/// [`dual::dual_tanh`], the plain function.
///
/// # Errors
///
/// The plain function's errors, or `NoValue` when propagation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::dual_tanh_u;
/// use num_core::measured::Measured;
/// let x = [Measured::new(0.5, 0.01)?, Measured::new(1.0, 0.02)?];
/// let r = dual_tanh_u(&x)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn dual_tanh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError> {
    let [a, b] = *x;
    let plain = dual::dual_tanh(&[a.value(), b.value()])?;
    let [_, d] = dual::dual_tanh(&[a.value(), 1.0])?;
    dual_analytic(x, plain, d, -2.0)
}

/// Copies measured coefficient values into the caller's workspace.
fn large_values<'a>(a: &[Measured<f64>], work: &'a mut [f64]) -> Result<&'a mut [f64], UError> {
    let values = work.get_mut(..a.len()).ok_or_else(|| {
        crate::error::invalid("work", "must hold at least the input coefficients")
    })?;
    for (v, m) in values.iter_mut().zip(a) {
        *v = m.value();
    }
    Ok(values)
}

/// Conjugates a measured large element, preserving each coefficient's standard deviation.
///
/// # Usage
///
/// Pass independent measured coefficients, an output slice, and `work` holding at least
/// `2 * a.len()` real values. Extra output and workspace entries are left unchanged.
///
/// # Precision
///
/// Precision: values match [`large::conj_large`] bit for bit. The derivative is +1 for
/// the real coefficient and -1 for the others, so standard deviations are unchanged.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#conj_large_u`
///
/// # See also
///
/// [`large::conj_large`], [`conj_u`].
///
/// # Errors
///
/// The plain function's errors, or `InvalidInput` for a short workspace or output.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::conj_large_u;
/// use num_core::measured::{Measured, Uncertain};
/// let a = [Measured::new(2.0, 0.1)?, Measured::new(0.5, 0.2)?];
/// let mut out = [Uncertain { value: 0.0, std_dev: 0.0, warning: None }; 2];
/// conj_large_u(&[-1], &a, &mut out, &mut [0.0; 4])?;
/// assert_eq!(out[1].std_dev.to_bits(), 0.2_f64.to_bits());
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn conj_large_u(
    gammas: &[i8],
    a: &[Measured<f64>],
    out: &mut [Uncertain<f64>],
    work: &mut [f64],
) -> Result<(), UError> {
    let (input, plain) = work
        .split_at_mut_checked(a.len())
        .ok_or_else(|| crate::error::invalid("work", "must hold twice the input coefficients"))?;
    let values = large_values(a, input)?;
    let plain = plain
        .get_mut(..a.len())
        .ok_or_else(|| crate::error::invalid("work", "must hold twice the input coefficients"))?;
    large::conj_large(gammas, values, plain)?;
    if out.len() < a.len() {
        return Err(
            crate::error::invalid("out", "must hold at least the input coefficients").into(),
        );
    }
    for ((o, m), v) in out.iter_mut().zip(a).zip(plain.iter()) {
        *o = Uncertain {
            value: *v,
            std_dev: m.std_dev(),
            warning: None,
        };
    }
    Ok(())
}

/// Norm of a large measured element, with its first-order standard deviation.
///
/// # Usage
///
/// Pass independent measured coefficients and `work` holding at least `a.len()` real values.
/// Workspace entries after the input coefficients are left unchanged.
///
/// # Precision
///
/// Precision: the value matches [`large::norm_large`] bit for bit. The derivative is
/// `2 w_i a_i`, where each norm weight is +1 or -1; `hypot` combines the contributions.
///
/// # References
///
/// - method: `docs/methods/uncertain.md#norm_large_u`
///
/// # See also
///
/// [`large::norm_large`], [`crate::uncertainty::norm_u`].
///
/// # Errors
///
/// The plain function's errors, `InvalidInput` for a short workspace, or `NoValue` when
/// the propagated standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::uncertain::norm_large_u;
/// use num_core::measured::Measured;
/// let a = [Measured::new(3.0, 0.1)?, Measured::new(4.0, 0.1)?];
/// let r = norm_large_u(&[-1], &a, &mut [0.0; 2])?;
/// assert!((r.std_dev - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_algebras::uncertain::UError>(())
/// ```
pub fn norm_large_u(
    gammas: &[i8],
    a: &[Measured<f64>],
    work: &mut [f64],
) -> Result<Uncertain<f64>, UError> {
    let values = large_values(a, work)?;
    let value = large::norm_large(gammas, values)?;
    let mut std_dev = 0.0;
    for m in a {
        let part = crate::error::fit(m.value().checked_mul(m.std_dev()))?;
        let part = crate::error::fit(part.checked_mul(2.0))?;
        std_dev = libm::hypot(std_dev, part);
    }
    if !std_dev.is_finite() {
        return Err(
            crate::error::no_value("the propagated standard deviation is not finite").into(),
        );
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}
