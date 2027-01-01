//! Quaternion rotations in `w, x, y, z` order, acting actively by `q (0,v) q*`.
//!
//! Every quaternion input is normalized with scaling; zero is an error. Matrices
//! are row-major. Angles are radians. Euler orders describe fixed (extrinsic)
//! axes: XYZ means `Rz(c) Ry(b) Rx(a)`. The last Euler angle is zero at lock.
//! Uncertainty uses independent, small **left** perturbations:
//! `R_actual = Exp([delta]x) R`, with a row-major 3 by 3 covariance of delta.
//! Propagation is first order; it omits terms quadratic in the covariances.
//!
//! Arithmetic stays in the caller's Float type and uses checked operations.
//! Citation: quaternion and differential definitions; read: none; locator: missing.

use crate::error::{fit, invalid, overflow};
use crate::{Error, Float};

/// Fixed-axis Euler sequence, applied in the order of its letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EulerOrder {
    /// X then Y then Z.
    Xyz,
    /// X then Z then Y.
    Xzy,
    /// Y then X then Z.
    Yxz,
    /// Y then Z then X.
    Yzx,
    /// Z then X then Y.
    Zxy,
    /// Z then Y then X.
    Zyx,
    /// X then Y then X.
    Xyx,
    /// X then Z then X.
    Xzx,
    /// Y then X then Y.
    Yxy,
    /// Y then Z then Y.
    Yzy,
    /// Z then X then Z.
    Zxz,
    /// Z then Y then Z.
    Zyz,
}

fn add<T: Float>(a: T, b: T) -> Result<T, Error> {
    fit(a.checked_add(b))
}
fn sub<T: Float>(a: T, b: T) -> Result<T, Error> {
    fit(a.checked_sub(b))
}
fn mul<T: Float>(a: T, b: T) -> Result<T, Error> {
    fit(a.checked_mul(b))
}
fn neg<T: Float>(a: T) -> Result<T, Error> {
    fit(a.checked_neg())
}
fn div<T: Float>(a: T, b: T) -> Result<T, Error> {
    finite(a / b)
}
fn finite<T: Float>(a: T) -> Result<T, Error> {
    if a.is_finite() {
        Ok(a)
    } else {
        Err(overflow())
    }
}
fn check<T: Float>(name: &'static str, a: &[T]) -> Result<(), Error> {
    if a.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}
fn at<T: Copy>(a: &[T], i: usize) -> Result<T, Error> {
    a.get(i).copied().ok_or_else(overflow)
}
fn put<T>(a: &mut [T], i: usize, x: T) -> Result<(), Error> {
    *a.get_mut(i).ok_or_else(overflow)? = x;
    Ok(())
}
fn unit<T: Float, const N: usize>(a: &[T; N], name: &'static str) -> Result<[T; N], Error> {
    check(name, a)?;
    let scale = a
        .iter()
        .fold(T::ZERO, |s, x| if x.abs() > s { x.abs() } else { s });
    if scale <= T::ZERO {
        return Err(invalid(name, "must have nonzero length"));
    }
    let mut out = [T::ZERO; N];
    let mut square = T::ZERO;
    for (dst, &x) in out.iter_mut().zip(a) {
        *dst = div(x, scale)?;
        square = add(square, mul(*dst, *dst)?)?;
    }
    let length = square.sqrt();
    for x in &mut out {
        *x = div(*x, length)?;
    }
    Ok(out)
}
fn norm3<T: Float>(a: &[T; 3]) -> Result<T, Error> {
    let [x, y, z] = *a;
    finite(x.hypot(y).hypot(z))
}
fn conjugate<T: Float>(q: [T; 4]) -> Result<[T; 4], Error> {
    let [w, x, y, z] = q;
    Ok([w, neg(x)?, neg(y)?, neg(z)?])
}
fn product<T: Float>(a: [T; 4], b: [T; 4]) -> Result<[T; 4], Error> {
    let [w, x, y, z] = a;
    let [v, i, j, k] = b;
    Ok([
        sub(sub(sub(mul(w, v)?, mul(x, i)?)?, mul(y, j)?)?, mul(z, k)?)?,
        sub(add(add(mul(w, i)?, mul(x, v)?)?, mul(y, k)?)?, mul(z, j)?)?,
        add(add(sub(mul(w, j)?, mul(x, k)?)?, mul(y, v)?)?, mul(z, i)?)?,
        add(sub(add(mul(w, k)?, mul(x, j)?)?, mul(y, i)?)?, mul(z, v)?)?,
    ])
}
fn transform<T: Float>(matrix: &[T; 9], v: &[T; 3]) -> Result<[T; 3], Error> {
    let mut out = [T::ZERO; 3];
    for (row, dst) in matrix.chunks_exact(3).zip(&mut out) {
        for (&r, &x) in row.iter().zip(v) {
            *dst = add(*dst, mul(r, x)?)?;
        }
    }
    Ok(out)
}

/// Applies the active rotation to a vector.
/// # Errors
/// Rejects zero/nonfinite quaternions, nonfinite vectors and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(rotate(&[1.0_f64, 0.0, 0.0, 0.0], &[1.0, 2.0, 3.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#rotate`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn rotate<T: Float>(q: &[T; 4], v: &[T; 3]) -> Result<[T; 3], Error> {
    let q = unit(q, "q")?;
    check("v", v)?;
    transform(&rotation_to_matrix(&q)?, v)
}

/// Converts a normalized quaternion to a row-major active rotation matrix.
/// # Errors
/// Rejects zero/nonfinite quaternions and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(rotation_to_matrix(&[1.0_f64, 0.0, 0.0, 0.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#rotation_to_matrix`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn rotation_to_matrix<T: Float>(q: &[T; 4]) -> Result<[T; 9], Error> {
    let [w, x, y, z] = unit(q, "q")?;
    let xx = mul(x, x)?;
    let yy = mul(y, y)?;
    let zz = mul(z, z)?;
    let xy = mul(x, y)?;
    let xz = mul(x, z)?;
    let yz = mul(y, z)?;
    let wx = mul(w, x)?;
    let wy = mul(w, y)?;
    let wz = mul(w, z)?;
    Ok([
        sub(T::ONE, mul(T::TWO, add(yy, zz)?)?)?,
        mul(T::TWO, sub(xy, wz)?)?,
        mul(T::TWO, add(xz, wy)?)?,
        mul(T::TWO, add(xy, wz)?)?,
        sub(T::ONE, mul(T::TWO, add(xx, zz)?)?)?,
        mul(T::TWO, sub(yz, wx)?)?,
        mul(T::TWO, sub(xz, wy)?)?,
        mul(T::TWO, add(yz, wx)?)?,
        sub(T::ONE, mul(T::TWO, add(xx, yy)?)?)?,
    ])
}

/// Converts a proper matrix to a quaternion using its largest squared component.
/// The maximum component residual of `M M^T - I` and `det(M)-1` must be
/// at most `128 * EPSILON`. No projection of invalid matrices is performed.
/// # Errors
/// Rejects nonfinite, reflected or nonorthogonal matrices and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(rotation_from_matrix(&[1.0_f64, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#rotation_from_matrix`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn rotation_from_matrix<T: Float>(matrix: &[T; 9]) -> Result<[T; 4], Error> {
    check("matrix", matrix)?;
    let tolerance = mul(T::from_f64(128.0), T::EPSILON)?;
    for i in 0..3 {
        for j in 0..3 {
            let mut dot = T::ZERO;
            for k in 0..3 {
                dot = add(dot, mul(at(matrix, i * 3 + k)?, at(matrix, j * 3 + k)?)?)?;
            }
            let target = if i == j { T::ONE } else { T::ZERO };
            if sub(dot, target)?.abs() > tolerance {
                return Err(invalid("matrix", "must be a proper rotation"));
            }
        }
    }
    let [a, b, c, d, e, f, g, h, i] = *matrix;
    let det = add(
        sub(
            mul(a, sub(mul(e, i)?, mul(f, h)?)?)?,
            mul(b, sub(mul(d, i)?, mul(f, g)?)?)?,
        )?,
        mul(c, sub(mul(d, h)?, mul(e, g)?)?)?,
    )?;
    if sub(det, T::ONE)?.abs() > tolerance {
        return Err(invalid("matrix", "must have determinant one"));
    }
    let candidates = [
        add(add(add(T::ONE, a)?, e)?, i)?,
        sub(sub(add(T::ONE, a)?, e)?, i)?,
        sub(add(sub(T::ONE, a)?, e)?, i)?,
        add(sub(sub(T::ONE, a)?, e)?, i)?,
    ];
    let mut largest = 0;
    for k in 1..4 {
        if at(&candidates, k)? > at(&candidates, largest)? {
            largest = k;
        }
    }
    let s = mul(T::TWO, at(&candidates, largest)?.sqrt())?;
    let main = mul(s, T::from_f64(0.25))?;
    let q = match largest {
        0 => [
            main,
            div(sub(h, f)?, s)?,
            div(sub(c, g)?, s)?,
            div(sub(d, b)?, s)?,
        ],
        1 => [
            div(sub(h, f)?, s)?,
            main,
            div(add(b, d)?, s)?,
            div(add(c, g)?, s)?,
        ],
        2 => [
            div(sub(c, g)?, s)?,
            div(add(b, d)?, s)?,
            main,
            div(add(f, h)?, s)?,
        ],
        _ => [
            div(sub(d, b)?, s)?,
            div(add(c, g)?, s)?,
            div(add(f, h)?, s)?,
            main,
        ],
    };
    unit(&q, "matrix")
}

/// Constructs a rotation from a nonzero axis and a finite angle in radians.
/// # Errors
/// Rejects zero/nonfinite axes, nonfinite angles and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(from_axis_angle(&[0.0_f64, 0.0, 1.0], 0.5).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#from_axis_angle`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn from_axis_angle<T: Float>(axis: &[T; 3], angle: T) -> Result<[T; 4], Error> {
    let [x, y, z] = unit(axis, "axis")?;
    check("angle", &[angle])?;
    let half = mul(angle, T::HALF)?;
    let sine = half.sin();
    Ok([half.cos(), mul(x, sine)?, mul(y, sine)?, mul(z, sine)?])
}

/// Returns a unit axis and a principal angle in `[0, pi]`.
/// Identity uses the X axis. Quaternion signs describe the same rotation.
/// # Errors
/// Rejects zero/nonfinite quaternions and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(to_axis_angle(&[1.0_f64, 0.0, 0.0, 0.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#to_axis_angle`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn to_axis_angle<T: Float>(q: &[T; 4]) -> Result<([T; 3], T), Error> {
    let mut q = unit(q, "q")?;
    if at(&q, 0)? < T::ZERO {
        for x in &mut q {
            *x = neg(*x)?;
        }
    }
    let [w, x, y, z] = q;
    let vector = [x, y, z];
    let length = norm3(&vector)?;
    if length <= T::ZERO {
        return Ok(([T::ONE, T::ZERO, T::ZERO], T::ZERO));
    }
    let axis = unit(&vector, "q")?;
    Ok((axis, mul(T::TWO, length.atan2(w))?))
}

/// Exponentiates a rotation vector (direction is the axis, length is the angle).
/// The small-angle branch avoids dividing an underflowed half-angle by its length.
/// # Errors
/// Rejects nonfinite vectors and unrepresentable vector lengths.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(from_rotation_vector(&[0.1_f64, 0.2, 0.3]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#from_rotation_vector`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn from_rotation_vector<T: Float>(vector: &[T; 3]) -> Result<[T; 4], Error> {
    check("vector", vector)?;
    let angle = norm3(vector)?;
    if angle <= T::EPSILON.sqrt() {
        let [x, y, z] = *vector;
        return unit(
            &[T::ONE, mul(x, T::HALF)?, mul(y, T::HALF)?, mul(z, T::HALF)?],
            "vector",
        );
    }
    from_axis_angle(vector, angle)
}

/// Returns the principal rotation vector, with length at most pi.
/// # Errors
/// Rejects zero/nonfinite quaternions and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(to_rotation_vector(&[1.0_f64, 0.0, 0.0, 0.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#to_rotation_vector`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn to_rotation_vector<T: Float>(q: &[T; 4]) -> Result<[T; 3], Error> {
    let (axis, angle) = to_axis_angle(q)?;
    let [x, y, z] = axis;
    Ok([mul(x, angle)?, mul(y, angle)?, mul(z, angle)?])
}

fn axes(order: EulerOrder) -> (usize, usize, usize, bool, bool) {
    use EulerOrder::{Xyx, Xyz, Xzx, Xzy, Yxy, Yxz, Yzx, Yzy, Zxy, Zxz, Zyx, Zyz};
    match order {
        Xyz => (0, 1, 2, false, false),
        Xzy => (0, 2, 1, true, false),
        Yxz => (1, 0, 2, true, false),
        Yzx => (1, 2, 0, false, false),
        Zxy => (2, 0, 1, false, false),
        Zyx => (2, 1, 0, true, false),
        Xyx => (0, 1, 2, false, true),
        Xzx => (0, 2, 1, true, true),
        Yxy => (1, 0, 2, true, true),
        Yzy => (1, 2, 0, false, true),
        Zxz => (2, 0, 1, false, true),
        Zyz => (2, 1, 0, true, true),
    }
}

/// Constructs a fixed-axis Euler rotation, applying the angles in letter order.
/// # Errors
/// Rejects nonfinite angles and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(from_euler(&[0.1_f64, 0.2, 0.3], EulerOrder::Xyz).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#from_euler`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn from_euler<T: Float>(angles: &[T; 3], order: EulerOrder) -> Result<[T; 4], Error> {
    check("angles", angles)?;
    let (i, j, k, _, repeated) = axes(order);
    let mut q = [T::ONE, T::ZERO, T::ZERO, T::ZERO];
    for (&angle, axis) in angles.iter().zip([i, j, if repeated { i } else { k }]) {
        let mut v = [T::ZERO; 3];
        put(&mut v, axis, T::ONE)?;
        q = product(from_axis_angle(&v, angle)?, q)?;
    }
    unit(&q, "angles")
}

/// Extracts fixed-axis Euler angles and a gimbal-lock flag.
/// At lock (`hypot` of the determining matrix entries <= `16 * EPSILON`),
/// the third angle is zero. Distinct-axis middle angles lie in `[-pi/2,pi/2]`;
/// repeated-axis middle angles lie in `[0,pi]` for even parity and `[-pi,0]`
/// for odd parity. The outer angles lie in `[-pi,pi]`.
/// # Errors
/// Rejects zero/nonfinite quaternions and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(to_euler(&[1.0_f64, 0.0, 0.0, 0.0], EulerOrder::Xyz).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#to_euler`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn to_euler<T: Float>(q: &[T; 4], order: EulerOrder) -> Result<([T; 3], bool), Error> {
    let matrix = rotation_to_matrix(q)?;
    let m = |i, j| at(&matrix, i * 3 + j);
    let (i, j, k, odd, repeated) = axes(order);
    let measure = if repeated {
        m(i, j)?.hypot(m(i, k)?)
    } else {
        m(i, i)?.hypot(m(j, i)?)
    };
    let lock = measure <= mul(T::from_f64(16.0), T::EPSILON)?;
    let (a, b, c) = if repeated {
        let b = measure.atan2(m(i, i)?);
        if lock {
            (neg(m(j, k)?)?.atan2(m(j, j)?), b, T::ZERO)
        } else {
            (m(i, j)?.atan2(m(i, k)?), b, m(j, i)?.atan2(neg(m(k, i)?)?))
        }
    } else {
        let b = neg(m(k, i)?)?.atan2(measure);
        if lock {
            (neg(m(j, k)?)?.atan2(m(j, j)?), b, T::ZERO)
        } else {
            (m(k, j)?.atan2(m(k, k)?), b, m(j, i)?.atan2(m(i, i)?))
        }
    };
    Ok((
        if odd {
            [neg(a)?, neg(b)?, neg(c)?]
        } else {
            [a, b, c]
        },
        lock,
    ))
}

/// Returns the shortest angular separation in `[0, pi]`, using relative quaternions.
/// # Errors
/// Rejects zero/nonfinite quaternion inputs and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(angle_between(&[1.0_f64, 0.0, 0.0, 0.0], &[0.0, 1.0, 0.0, 0.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#angle_between`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn angle_between<T: Float>(a: &[T; 4], b: &[T; 4]) -> Result<T, Error> {
    let a = unit(a, "a")?;
    let b = unit(b, "b")?;
    let [w, x, y, z] = product(conjugate(a)?, b)?;
    mul(T::TWO, norm3(&[x, y, z])?.atan2(w.abs()))
}

/// Interpolates along the shortest arc, including antipodal quaternion signs.
/// `t` is in `[0,1]`. A relative rotation-vector exponential avoids cancellation
/// for nearly equal rotations; at an exact half-turn either shortest arc is valid.
/// # Errors
/// Rejects invalid quaternions, nonfinite/out-of-range t and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(slerp(&[1.0_f64, 0.0, 0.0, 0.0], &[0.0, 1.0, 0.0, 0.0], 0.5).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#slerp`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn slerp<T: Float>(a: &[T; 4], b: &[T; 4], t: T) -> Result<[T; 4], Error> {
    let a = unit(a, "a")?;
    let b = unit(b, "b")?;
    check("t", &[t])?;
    if t < T::ZERO || t > T::ONE {
        return Err(invalid("t", "must be in [0,1]"));
    }
    let mut vector = to_rotation_vector(&product(conjugate(a)?, b)?)?;
    for x in &mut vector {
        *x = mul(*x, t)?;
    }
    unit(&product(a, from_rotation_vector(&vector)?)?, "q")
}

fn jacobi<T: Float>(
    matrix: &mut [T; 16],
    vectors: &mut [T; 16],
    p: usize,
    q: usize,
) -> Result<(), Error> {
    let off = at(matrix, p * 4 + q)?;
    if off.abs() <= T::EPSILON {
        return Ok(());
    }
    let difference = sub(at(matrix, q * 4 + q)?, at(matrix, p * 4 + p)?)?;
    let angle = mul(T::HALF, mul(T::TWO, off)?.atan2(difference))?;
    let c = angle.cos();
    let s = angle.sin();
    for k in 0..4 {
        let x = at(matrix, k * 4 + p)?;
        let y = at(matrix, k * 4 + q)?;
        put(matrix, k * 4 + p, sub(mul(c, x)?, mul(s, y)?)?)?;
        put(matrix, k * 4 + q, add(mul(s, x)?, mul(c, y)?)?)?;
        let x = at(vectors, k * 4 + p)?;
        let y = at(vectors, k * 4 + q)?;
        put(vectors, k * 4 + p, sub(mul(c, x)?, mul(s, y)?)?)?;
        put(vectors, k * 4 + q, add(mul(s, x)?, mul(c, y)?)?)?;
    }
    for k in 0..4 {
        let x = at(matrix, p * 4 + k)?;
        let y = at(matrix, q * 4 + k)?;
        put(matrix, p * 4 + k, sub(mul(c, x)?, mul(s, y)?)?)?;
        put(matrix, q * 4 + k, add(mul(s, x)?, mul(c, y)?)?)?;
    }
    put(matrix, p * 4 + q, T::ZERO)?;
    put(matrix, q * 4 + p, T::ZERO)
}

/// Computes a weighted rotation mean by the largest eigenvector of `sum w q q^T`.
/// Weights are nonnegative, with a positive sum; quaternion signs have no effect.
/// A repeated largest eigenvalue has no unique mean: a deterministic eigenvector
/// is returned. Scaling the weights before accumulation prevents large-weight overflow.
/// # Errors
/// Rejects empty/mismatched inputs, invalid quaternions/weights and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(mean_rotation(&[[1.0_f64, 0.0, 0.0, 0.0]], &[1.0]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#mean_rotation`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn mean_rotation<T: Float>(quaternions: &[[T; 4]], weights: &[T]) -> Result<[T; 4], Error> {
    if quaternions.is_empty() || quaternions.len() != weights.len() {
        return Err(invalid("weights", "one weight per quaternion, nonempty"));
    }
    check("weights", weights)?;
    let mut scale = T::ZERO;
    for &w in weights {
        if w < T::ZERO {
            return Err(invalid("weights", "must be nonnegative"));
        }
        if w > scale {
            scale = w;
        }
    }
    if scale <= T::ZERO {
        return Err(invalid("weights", "must have positive sum"));
    }
    let mut total = T::ZERO;
    for &w in weights {
        total = add(total, div(w, scale)?)?;
    }
    let mut matrix = [T::ZERO; 16];
    for (q, &w) in quaternions.iter().zip(weights) {
        let q = unit(q, "quaternions")?;
        let w = div(div(w, scale)?, total)?;
        for i in 0..4 {
            for j in 0..4 {
                let term = mul(w, mul(at(&q, i)?, at(&q, j)?)?)?;
                let index = i * 4 + j;
                let value = add(at(&matrix, index)?, term)?;
                put(&mut matrix, index, value)?;
            }
        }
    }
    let mut vectors = [T::ZERO; 16];
    for i in 0..4 {
        put(&mut vectors, i * 4 + i, T::ONE)?;
    }
    for _ in 0..32 {
        for p in 0..4 {
            for q in p + 1..4 {
                jacobi(&mut matrix, &mut vectors, p, q)?;
            }
        }
    }
    let mut largest = 0;
    for i in 1..4 {
        if at(&matrix, i * 4 + i)? > at(&matrix, largest * 4 + largest)? {
            largest = i;
        }
    }
    unit(
        &[
            at(&vectors, largest)?,
            at(&vectors, 4 + largest)?,
            at(&vectors, 8 + largest)?,
            at(&vectors, 12 + largest)?,
        ],
        "mean",
    )
}

fn covariance<T: Float>(name: &'static str, covariance: &[T; 9]) -> Result<(), Error> {
    check(name, covariance)?;
    let scale = covariance
        .iter()
        .fold(T::ZERO, |s, x| if x.abs() > s { x.abs() } else { s });
    if scale <= T::ZERO {
        return Ok(());
    }
    let tolerance = mul(T::from_f64(128.0), T::EPSILON)?;
    let mut a = [T::ZERO; 9];
    for (dst, &x) in a.iter_mut().zip(covariance) {
        *dst = div(x, scale)?;
    }
    for i in 0..3 {
        if at(&a, i * 3 + i)? < T::ZERO {
            return Err(invalid(name, "must be positive semidefinite"));
        }
        for j in 0..i {
            if sub(at(&a, i * 3 + j)?, at(&a, j * 3 + i)?)?.abs() > tolerance {
                return Err(invalid(name, "must be symmetric"));
            }
        }
    }
    // A scaled Cholesky factor tests the full PSD condition, including rank deficiency.
    let mut lower = [T::ZERO; 9];
    for i in 0..3 {
        for j in 0..=i {
            let mut residual = at(&a, i * 3 + j)?;
            for k in 0..j {
                residual = sub(
                    residual,
                    mul(at(&lower, i * 3 + k)?, at(&lower, j * 3 + k)?)?,
                )?;
            }
            let pivot = at(&lower, j * 3 + j)?;
            let value = if i == j {
                if residual < neg(tolerance)? {
                    return Err(invalid(name, "must be positive semidefinite"));
                }
                if residual > T::ZERO {
                    residual.sqrt()
                } else {
                    T::ZERO
                }
            } else if pivot > T::ZERO {
                div(residual, pivot)?
            } else {
                if residual.abs() > tolerance {
                    return Err(invalid(name, "must be positive semidefinite"));
                }
                T::ZERO
            };
            put(&mut lower, i * 3 + j, value)?;
        }
    }
    Ok(())
}
fn propagate<T: Float>(jacobian: &[T; 9], covariance: &[T; 9]) -> Result<[T; 9], Error> {
    let mut out = [T::ZERO; 9];
    for i in 0..3 {
        for j in 0..3 {
            let mut sum = T::ZERO;
            for k in 0..3 {
                for l in 0..3 {
                    sum = add(
                        sum,
                        mul(
                            mul(at(jacobian, i * 3 + k)?, at(covariance, k * 3 + l)?)?,
                            at(jacobian, j * 3 + l)?,
                        )?,
                    )?;
                }
            }
            put(&mut out, i * 3 + j, sum)?;
        }
    }
    Ok(out)
}
fn sum_cov<T: Float>(a: [T; 9], b: [T; 9]) -> Result<[T; 9], Error> {
    let mut out = a;
    for (x, y) in out.iter_mut().zip(b) {
        *x = add(*x, y)?;
    }
    Ok(out)
}

/// Rotates a vector and propagates independent rotation and vector covariances.
/// With `y=R v`, returns `R Cv R^T + [y]x Cq [y]x^T`.
/// # Errors
/// Rejects invalid values/covariances (symmetric PSD within `128 * EPSILON`
/// after scaling by the largest entry), and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(rotate_u(&[1.0_f64, 0.0, 0.0, 0.0], &[0.0; 9], &[1.0, 0.0, 0.0], &[0.0; 9]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#rotate_u`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn rotate_u<T: Float>(
    q: &[T; 4],
    cq: &[T; 9],
    v: &[T; 3],
    cv: &[T; 9],
) -> Result<([T; 3], [T; 9]), Error> {
    let q = unit(q, "q")?;
    covariance("cq", cq)?;
    check("v", v)?;
    covariance("cv", cv)?;
    let matrix = rotation_to_matrix(&q)?;
    let y = transform(&matrix, v)?;
    let [x, yv, z] = y;
    let skew = [
        T::ZERO,
        neg(z)?,
        yv,
        z,
        T::ZERO,
        neg(x)?,
        neg(yv)?,
        x,
        T::ZERO,
    ];
    Ok((y, sum_cov(propagate(&matrix, cv)?, propagate(&skew, cq)?)?))
}

/// Composes `a b` (b acts first) with independent left rotation covariances.
/// Returns `Ca + Ra Cb Ra^T` and the normalized product quaternion.
/// # Errors
/// Rejects invalid quaternions/covariances and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(compose_u(&[1.0_f64, 0.0, 0.0, 0.0], &[0.0; 9], &[1.0, 0.0, 0.0, 0.0], &[0.0; 9]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#compose_u`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn compose_u<T: Float>(
    a: &[T; 4],
    ca: &[T; 9],
    b: &[T; 4],
    cb: &[T; 9],
) -> Result<([T; 4], [T; 9]), Error> {
    let a = unit(a, "a")?;
    covariance("ca", ca)?;
    let b = unit(b, "b")?;
    covariance("cb", cb)?;
    Ok((
        unit(&product(a, b)?, "q")?,
        sum_cov(*ca, propagate(&rotation_to_matrix(&a)?, cb)?)?,
    ))
}

/// Inverts a rotation with left covariance, returning `R^T C R`.
/// # Errors
/// Rejects invalid quaternions/covariances and arithmetic overflow.
/// # Usage
/// Pass fixed-size arrays; the result owns its values and allocates nothing.
/// **Precision:** caller-type arithmetic through libm; see the module conventions.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Examples
/// ```
/// use ricemath_algebras::rotation::*;
/// assert!(inverse_rotation_u(&[1.0_f64, 0.0, 0.0, 0.0], &[0.0; 9]).is_ok());
/// ```
/// # References
///
/// - method: `docs/methods/rotation.md#inverse_rotation_u`
///
/// # See also
/// [`rotate`], [`rotation_to_matrix`], [`to_rotation_vector`].
pub fn inverse_rotation_u<T: Float>(
    q: &[T; 4],
    covariance_q: &[T; 9],
) -> Result<([T; 4], [T; 9]), Error> {
    let q = unit(q, "q")?;
    covariance("covariance_q", covariance_q)?;
    let inverse = conjugate(q)?;
    Ok((
        inverse,
        propagate(&rotation_to_matrix(&inverse)?, covariance_q)?,
    ))
}

#[rustfmt::skip]
#[path = "generated/rotation.rs"]
mod forms;
pub use forms::*;
