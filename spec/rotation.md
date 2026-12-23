# Rotation specification

status: implemented
row: ALGEBRAS-HYPER-QUATERNION-ROTATIONS
module: rotation

The conventions, domains, formulas and bounds are in [the rotation guide](../docs/rotation.md).
The module uses checked caller-type arithmetic and libm, with no allocation.
No existing function or fixture is changed. The public signatures are:

```rust
pub fn rotate<T: Float>(q: &[T; 4], v: &[T; 3]) -> Result<[T; 3], Error>;
pub fn rotation_to_matrix<T: Float>(q: &[T; 4]) -> Result<[T; 9], Error>;
pub fn rotation_from_matrix<T: Float>(matrix: &[T; 9]) -> Result<[T; 4], Error>;
pub fn from_axis_angle<T: Float>(axis: &[T; 3], angle: T) -> Result<[T; 4], Error>;
pub fn to_axis_angle<T: Float>(q: &[T; 4]) -> Result<([T; 3], T), Error>;
pub fn from_rotation_vector<T: Float>(vector: &[T; 3]) -> Result<[T; 4], Error>;
pub fn to_rotation_vector<T: Float>(q: &[T; 4]) -> Result<[T; 3], Error>;
pub fn from_euler<T: Float>(angles: &[T; 3], order: EulerOrder) -> Result<[T; 4], Error>;
pub fn to_euler<T: Float>(q: &[T; 4], order: EulerOrder) -> Result<([T; 3], bool), Error>;
pub fn angle_between<T: Float>(a: &[T; 4], b: &[T; 4]) -> Result<T, Error>;
pub fn slerp<T: Float>(a: &[T; 4], b: &[T; 4], t: T) -> Result<[T; 4], Error>;
pub fn mean_rotation<T: Float>(quaternions: &[[T; 4]], weights: &[T]) -> Result<[T; 4], Error>;
pub fn rotate_u<T: Float>(
    q: &[T; 4],
    cq: &[T; 9],
    v: &[T; 3],
    cv: &[T; 9],
) -> Result<([T; 3], [T; 9]), Error>;
pub fn compose_u<T: Float>(
    a: &[T; 4],
    ca: &[T; 9],
    b: &[T; 4],
    cb: &[T; 9],
) -> Result<([T; 4], [T; 9]), Error>;
pub fn inverse_rotation_u<T: Float>(
    q: &[T; 4],
    covariance_q: &[T; 9],
) -> Result<([T; 4], [T; 9]), Error>;
```

Citation: quaternion action and first-order differential definitions derived here;
read: none; locator: missing. No book or paper text was read.

Validation routes (tests/rotation.rs):

- O: `oracle_rows` replays 90-digit mpmath Hamilton products and Rodrigues matrices.
  `given_small_and_pi_angles_when_converted_then_relative_accuracy` covers relative
  error near identity and pi.
- X: `oracle_rows` replays independent scipy Rotation values for rotation,
  matrices, all Euler orders, axis-angle, rotation vectors and weighted means.
  For covariance no external function is used; route S is the seeded independent
  Monte Carlo experiment in `given_seeded_samples_when_propagated_then_covariances_match_sampling_error`.
- P: `given_random_quaternions_when_converted_then_same_rotation` covers round trips;
  `given_lock_and_interpolation_edges_when_run_then_documented_choice` covers lock,
  antipodes and the largest eigenvector; `given_invalid_or_scaled_inputs_when_run_then_checked_results`
  covers scaling, invalid matrices and non-PSD covariance. f32 has a separate test.

Fixture generator: tools/oracle/gen_rotation.py (90 digits; independent scipy values).
Fixtures: tests/fixtures/rotation.tsv, tests/fixtures/rotation_f32.tsv.
Types: f32, f64. Public functions: rotate, rotation_to_matrix, rotation_from_matrix, from_axis_angle, to_axis_angle, from_rotation_vector, to_rotation_vector, from_euler, to_euler, angle_between, slerp, mean_rotation, rotate_u, compose_u, inverse_rotation_u.
