# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: `Signature` (gammas in {-1, 0, 1}, at most 6 levels, named constants), the sealed
  traits `Scalar` (i64, f32, f64; checked operations) and `Float` (f32, f64, libm), `Error`.
- `cd` (`basis_product`, `mul`, `conj`, `norm`) for i64, f32 and f64. Unit tests and the replay of
  every fixture row.
- Stub modules and specs for the other 32 functions; fixtures for all 36 functions (exact values in
  `exact.tsv`, floats in `values.tsv` and `values_f32.tsv`); fixture, spec and lint checks in the gate.
