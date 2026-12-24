# Spec: symmetries of the octonions (`src/octonion_symmetry.rs`)

Status: implemented. Row `ALGEBRAS-OCT-SYMMETRIES-G2-AND-TRIALITY`. Test file: `tests/octonion_symmetry.rs`.

Citations: none read (`read: none`, locator `missing`); every formula is derived in the module doc and
tested exactly.

Functions: `derivation_matrix`, `is_derivation`, `derivation_defect`, `is_automorphism`,
`automorphism_defect`, `derivation_basis`, `automorphism_from_triple`,
`automorphism_from_triple_float`, `exp_derivation`, `triality_matrices`, `triality_identity_holds`.

Routes: P only. Exact checks use `i64` and `Ratio` with the product of `crate::cd::mul`; the rank 14 is
found by exact elimination over `Ratio` in the test. No library has these functions, and no fixture is
used.

Not written: no fixture file, no oracle generator, no port to the other languages (the pending list
of `go/split_quaternion_test.go` holds the names).
