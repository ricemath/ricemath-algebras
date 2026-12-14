I will inspect the retained Ada tests and the existing crate structure.
I will implement the missing fixture, float, and replay helpers within the task scope.
I will preserve the acceptance criteria and verify the focused tests and project gate.
Inspection found only test helpers and the constant conversion in product code; checking local libm availability before the float implementation.
Registered the permissive locked libm source after its licence check. Added float-helper tests first; next implement constants, bit helpers, scalbn, and ilogb.
The new tests failed on the missing product API as expected. Implemented the generic ilogb/scalbn ports and fixed a retained malformed-row test whose exception escaped its handler.
All nine focused AUnit tests passed. Fixed the replay helper to retain binary64 oracle precision for Float rows; added a rounding regression and started the full gate.
The precision regression passes. Expanded scale2 checks to signed zeros, subnormal ties, and overflow; full gate is compiling the Rust test targets.
