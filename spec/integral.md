# Spec: integral quaternions and octonions (`src/integral.rs`)

Status: implemented. Row `ALGEBRAS-OCT-INTEGRAL-QUATERNIONS-AND-OCTONIONS`. Test file: `tests/integral.rs`.

Citations: none read (`read: none`, locator `missing`); every formula is derived in the module doc and
tested exactly.

Functions: `is_hurwitz`, `is_integral_octonion`, `hurwitz_mul`, `hurwitz_norm`, `integral_octonion_mul`,
`octonion_norm`, `hurwitz_count`, `octonion_count`, `hurwitz_for_each`, `octonion_for_each`,
`hurwitz_unit`, `octonion_unit`, `hurwitz_nearest`, `hurwitz_nearest_exact`, `octonion_nearest`,
`octonion_nearest_exact`, and the four `*_div_rem_*` functions.

Routes: P only. Each result is checked with `crate::cd::mul` and with exact `Ratio` distances; no
library has these functions, and no fixture is used.

Not written: no fixture file, no oracle generator, no port to the other languages (the pending list
of `go/split_quaternion_test.go` holds the names).
