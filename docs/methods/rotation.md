# Methods of src/rotation.rs

Quaternions are `[w, x, y, z]`; a rotation acts as `q (0, v) q*`. Matrices are row-major 3 x 3. Angles are radians. Every quaternion input is first made a unit quaternion: divide by the largest `|q_i|` (zero gives InvalidInput), then by the length. A float that is not finite is InvalidInput; every operation is checked and an overflow is NoValue. No source was read for this module; the module doc names "quaternion and differential definitions" with `read: none`.

## rotate

**What it calculates:** the vector `v` rotated by `q`.

**Equation:** `R(q) v`.

**Steps the code does:** normalizes `q`; checks `v`; builds `R(q)` with `rotation_to_matrix`; multiplies matrix and vector with checked sums.

**Range and errors:** nonzero `q`, finite `v`.

**Source:** no source was read; the equivalence with `q (0, v) q*` is not derived here.

## rotation_to_matrix

**What it calculates:** the matrix of the rotation of `q`.

**Equation:** with `q = (w, x, y, z)` unit: row 1 `[1 - 2(y^2 + z^2), 2(xy - wz), 2(xz + wy)]`, row 2 `[2(xy + wz), 1 - 2(x^2 + z^2), 2(yz - wx)]`, row 3 `[2(xz - wy), 2(yz + wx), 1 - 2(x^2 + y^2)]`.

**Steps the code does:** normalizes `q`; forms the six products `xx, yy, zz, xy, xz, yz` and `wx, wy, wz`; fills the nine entries with checked arithmetic.

**Range and errors:** nonzero `q`.

**Source:** no source was read; not derived here.

## rotation_from_matrix

**What it calculates:** a unit quaternion (with the sign chosen by the branch) of a rotation matrix.

**Steps the code does:** checks the entries are finite; checks `M M^T = I` within `128 eps` and `det M = 1` within `128 eps` (else InvalidInput `matrix`); forms the four candidates `1 + a + e + i`, `1 + a - e - i`, `1 - a + e - i`, `1 - a - e + i` (trace form, `a, e, i` the diagonal); takes the largest; `s = 2 sqrt(largest)`; the main component is `s / 4`, the other three are differences or sums of off-diagonal entries divided by `s`; normalizes.

**Range and errors:** proper rotation matrices only.

**Source:** no source was read; the branch formulas are not derived here.

## from_axis_angle

**What it calculates:** the quaternion of the rotation by `angle` around `axis`.

**Equation:** `q = (cos(angle/2), sin(angle/2) u)`, `u` the unit axis.

**Steps the code does:** normalizes `axis` (zero gives InvalidInput); checks `angle`; `half = angle * 0.5`; `sin` and `cos` of `half`; multiplies the axis.

**Range and errors:** nonzero axis, finite angle.

**Definition:** the quaternion of a rotation about a unit axis by an angle is `(cos(angle/2), sin(angle/2) u)` by definition.

## to_axis_angle

**What it calculates:** the unit axis and the angle of a quaternion, with `w >= 0` made first.

**Equation:** `angle = 2 atan2(|(x, y, z)|, w)`, axis = `(x, y, z) / |(x, y, z)|`.

**Steps the code does:** normalizes `q`; negates it if `w < 0`; `|(x, y, z)|` by chained `hypot`; a zero length returns axis `[1, 0, 0]` and angle 0; otherwise normalizes the vector part and returns `2 atan2(length, w)`.

**Range and errors:** nonzero `q`. The angle is in `[0, pi]`.

**Source:** no source was read; not derived here.

## from_rotation_vector

**What it calculates:** the quaternion of a rotation vector (axis times angle).

**Steps the code does:** checks the vector; `angle = |vector|`; if `angle <= sqrt(eps)` the quaternion is `(1, x/2, y/2, z/2)` normalized; otherwise `from_axis_angle(vector, angle)`.

**Range and errors:** finite vectors.

**Source:** no source was read. The small-angle branch is a first-order form and is not derived here.

## to_rotation_vector

**What it calculates:** the rotation vector `angle * axis` of a quaternion.

**Steps the code does:** `to_axis_angle`, then each axis component times the angle.

**Range and errors:** as `to_axis_angle`.

**Source:** no source was read; not derived here.

## from_euler

**What it calculates:** the quaternion of three Euler angles in one of 12 orders.

**Equation:** fixed (extrinsic) axes, XYZ means `Rz(c) Ry(b) Rx(a)`; the quaternion is the product of the three axis quaternions, the first angle on the right.

**Steps the code does:** checks the angles; `axes(order)` gives the three axis indices (a repeated order uses the first axis again for the third angle); starts at `(1, 0, 0, 0)` and for each angle multiplies `from_axis_angle(axis, angle) * q`; normalizes.

**Range and errors:** finite angles.

**Source:** no source was read; the order table is the code's choice and is not checked against a published table.

## to_euler

**What it calculates:** three Euler angles and a lock flag.

**Steps the code does:** builds the matrix of `q`; for a proper order (all different axes) the middle angle is `atan2(-m_ki, hypot(m_ii, m_ji))`, for a repeated order `atan2(hypot(m_ij, m_ik), m_ii)`; the lock flag is set when the measure `hypot(...)` is at or below `16 eps`; then the first angle comes from `atan2` of matrix entries and the last angle is 0; when not locked both outer angles are from `atan2` of matrix entries; an odd order negates all three angles.

**Range and errors:** nonzero `q`.

**Source:** no source was read; the entry choices are not derived here.

## angle_between

**What it calculates:** the angle of the relative rotation of two quaternions.

**Equation:** `2 atan2(|v|, |w|)` for `a* b = (w, v)`.

**Steps the code does:** normalizes both; forms the product `conj(a) b`; `2 atan2(|(x, y, z)|, |w|)`.

**Range and errors:** result in `[0, pi]`; nonzero inputs.

**Source:** no source was read; not derived here.

## slerp

**What it calculates:** the rotation at fraction `t` on the geodesic from `a` to `b`.

**Equation:** `a exp(t log(a* b))`.

**Steps the code does:** normalizes `a` and `b`; checks `t` in `[0, 1]` (InvalidInput `t`); the rotation vector of `conj(a) b` with `to_rotation_vector`, each component times `t`; `from_rotation_vector`; multiplies on the left by `a`; normalizes.

**Range and errors:** `t` in `[0, 1]`.

**Source:** no source was read; not derived here.

## mean_rotation

**What it calculates:** the weighted mean rotation of unit quaternions.

**Equation:** the unit eigenvector of the largest eigenvalue of `sum w_i q_i q_i^T` (weights summing to 1).

**Steps the code does:** needs a nonempty slice and one finite nonnegative weight for each quaternion with a positive largest weight; scales the weights by the largest and by their sum; adds `w q q^T` into a 4 x 4 matrix; runs 32 sweeps of Jacobi rotations (a rotation is skipped when `|off| <= eps`); takes the eigenvector of the largest diagonal entry; normalizes.

**Range and errors:** InvalidInput `weights` for a length mismatch, a negative weight or no positive weight.

**Source:** no source was read; not derived here. The sign of the result is not fixed.

## rotate_u

**What it calculates:** `R(q) v` and a 3 x 3 covariance of the result.

**Equation:** `C = R C_v R^T + [y]x C_q [y]x^T`, `y = R v`, `[y]x` the skew matrix of `y`; `C_q` is the covariance of a left perturbation of the rotation.

**Steps the code does:** normalizes `q`; validates both covariances (finite, symmetric within `128 eps`, positive semidefinite by a scaled Cholesky test); rotates `v`; builds the skew matrix of the result; adds the two sandwiches.

**Range and errors:** InvalidInput `cq` or `cv` for a bad covariance.

**Source:** no source was read; first-order propagation is not derived here.

## compose_u

**What it calculates:** the product rotation `a b` and its covariance.

**Equation:** `C = C_a + R(a) C_b R(a)^T` (left perturbations).

**Steps the code does:** normalizes both; validates both covariances; the product quaternion normalized; the sum of `C_a` and the sandwich of `C_b` with `R(a)`.

**Range and errors:** as `rotate_u`.

**Source:** no source was read; not derived here.

## inverse_rotation_u

**What it calculates:** the inverse rotation `q*` and its covariance.

**Equation:** `C = R(q*) C_q R(q*)^T`.

**Steps the code does:** normalizes `q`; validates the covariance; conjugates; sandwiches the covariance with the matrix of the inverse.

**Range and errors:** as `rotate_u`.

**Source:** no source was read; not derived here.
