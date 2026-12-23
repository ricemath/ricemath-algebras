# Quaternion rotations and uncertainty

Use `ricemath_algebras::rotation` with `f32` or `f64`. Quaternions are
`[w, x, y, z]`, with Hamilton multiplication and right-handed active rotations:
`(0, v_out) = q (0, v_in) q*`. Every input quaternion is normalized after
scaling by its largest component, so finite nonzero scales have no effect.
The zero quaternion is an error. All angles are radians; matrices and
covariances are flat row-major arrays. The module needs no allocation or std.

`rotate` applies the rotation. `rotation_to_matrix` and `rotation_from_matrix`
convert matrices; the latter chooses the largest squared quaternion component
so every trace, including a half turn, has a stable branch. It rejects a matrix
when any entry of `M M^T - I` or `det(M)-1` exceeds `128 * EPSILON` in magnitude.
A reflection is an error. It does not repair invalid matrices.

`from_axis_angle` accepts any finite nonzero axis. `to_axis_angle` returns an
angle in `[0, pi]`, reversing the axis when needed. For identity it returns
`([1,0,0],0)`. At pi either axis sign represents the same rotation.
`from_rotation_vector` uses vector length as angle and vector direction as
axis; the zero vector gives identity. `to_rotation_vector` uses the principal
angle, so its length is at most pi. `atan2` of the vector length and scalar
component preserves small angles; it avoids subtracting nearly equal cosines.
Subnormal inputs can round to zero in the caller's type.

`EulerOrder` contains all twelve fixed-axis orders: Xyz, Xzy, Yxz, Yzx, Zxy,
Zyx, Xyx, Xzx, Yxy, Yzy, Zxz and Zyz. `from_euler([a,b,c], Xyz)` means
`Rz(c) Ry(b) Rx(a)`; these are extrinsic rotations. `to_euler` returns
`(angles, locked)`. For distinct axes, the middle angle is in `[-pi/2, pi/2]`.
For repeated axes it is in `[0,pi]` for Xyx, Yzy, Zxz, and `[-pi,0]` for
Xzx, Yxy, Zyz. Outer angles are in `[-pi,pi]`. At lock the third angle is zero;
the first absorbs the remaining rotation. Lock is detected when the hypot
of the two determining matrix entries is at most `16 * EPSILON`.

`angle_between` returns the shortest separation in `[0,pi]`. `slerp` follows
the short arc for `t` in `[0,1]`, using the exponential of the relative rotation
vector. Opposite quaternion signs describe one rotation and produce no long
arc. At exactly pi either shortest arc is valid. `mean_rotation` accepts a
slice of quaternions and one nonnegative weight each, with positive total.
It selects a largest eigenvector of the symmetric 4 by 4 matrix `sum w q q^T`
using Jacobi rotations. A repeated largest eigenvalue means the mean is not
unique; the function chooses a deterministic eigenvector. Weights are scaled
before accumulation, and quaternion signs have no effect on the mean.

## Uncertainty

A quaternion has four constrained components. Rotation uncertainty instead
uses the three components of a small rotation vector delta in the **output
(world) frame**, acting on the **left**:

`R_actual = Exp([delta]x) R`, `Cov(delta) = C`.

All input covariances are independent; these functions do not model correlations
between separate inputs. The output is a value and a 3 by 3 covariance:

- `rotate_u(q,Cq,v,Cv)`: with `y=R v`, covariance is
  `R Cv R^T + [y]x Cq [y]x^T`.
- `compose_u(a,Ca,b,Cb)`: applies b first, then a; the covariance of the
  left perturbation of `Ra Rb` is `Ca + Ra Cb Ra^T`.
- `inverse_rotation_u(q,C)`: inverse covariance is `R^T C R`.

These are first derivatives. Quadratic terms and bias from large uncertainties
are omitted, so use small angular errors. Covariances must be finite, symmetric
and positive semidefinite. The PSD test uses a scaled Cholesky factor, accepting
roundoff residuals up to `128 * EPSILON` after division by the largest entry.
Negative diagonal entries are rejected. Rank-deficient and zero matrices are
valid. Arithmetic overflow returns `NoValue`; invalid inputs return `InvalidInput`.

## Validation and bounds

`tests/rotation.rs` proves round trips on 200 seeded quaternions for every form
and Euler order (angular error at most `4e-14` rad for f64); f32 conversions use
`3e-6` rad. Axis-aligned angles down to `1e-300` (f64) and `1e-30` (f32) retain
relative error within `2e-15` and `3e-7`, respectively, including near pi.
These are test-domain bounds, not a uniform relative bound for Euler angles at
lock, for axes at identity, or for angles after arbitrary input quantization.

The generated references in `tests/fixtures/rotation*.tsv` compare against
90-digit mpmath definitions and independent scipy Rotation values, with a
component bound `256 * EPSILON * max(1, abs(reference))`. No upstream code is
ported. The generator is `tools/oracle/gen_rotation.py`. A seeded Monte Carlo
check compares first-order covariances within six percent of the geometric
mean of diagonal variances, including off-diagonal entries. It uses 30,000
samples and small anisotropic perturbations.

Citation: formulas derived from the quaternion action, Rodrigues expansion,
and first-order differentials; read: none; locator: missing.
