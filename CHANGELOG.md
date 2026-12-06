# Changelog

## Unreleased

- `python/`: unpublished ctypes package with fixture bit replay, concurrent-call tests and a checked example in [docs/python.md](docs/python.md).

- `capi/`: unpublished C99 library with 55 numeric and property functions, three utilities, caller-owned error details, tests and a checked example in [docs/c-api.md](docs/c-api.md).

## 0.1.0

- Shared API: `Signature` (gammas in {-1, 0, 1}, at most 6 levels), sealed `Scalar`
  (`i64`, `f32`, `f64`; checked operations) and `Float` (`f32`, `f64`, `libm`) traits, `Error`.
- `cd`: `basis_product`, `mul`, `conj`, `norm`.
- `properties`: `is_commutative`, `is_associative`, `is_alternative`, `is_flexible`,
  `is_composition`.
- `division`: `inverse`, `div_right`, `div_left`, `commutator`, `associator`.
- `exp_log`: `exp`, `ln`, `powf`.
- `split_complex`: `split_polar`, `split_from_polar`, `to_null_basis`, `from_null_basis`.
- `split_quaternion`: `split_quaternion_to_matrix`, `split_quaternion_from_matrix`,
  `split_quaternion_kind`.
- `dual`: `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`, `dual_cosh`, `dual_tanh`,
  `dual_atan`, `dual_sqrt`, `dual_powf`.
- `matrix`: `left_mul_matrix`, `right_mul_matrix`, `cross7`.
- All 36 functions re-exported at the crate root; no allocation or unsafe code; `no_std`
  without default features; `libm` is the only dependency.
- Oracle fixtures, exact and bounded float replay, independent identities, validation report
  and README measurements; fixture, spec and lint standard v1 checks in the offline gate.
- Release dry run and owner checklist; `publish = false` retained. Nothing published.
