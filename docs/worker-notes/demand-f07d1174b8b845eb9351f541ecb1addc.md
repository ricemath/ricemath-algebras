# Dual number functions

Implement nine elementary dual-number functions in `src/dual.rs` (`f(a+be) = f(a) + b f'(a) e`), write `tests/dual.rs` replay and route P tests first, then set `status: implemented` in `spec/dual.yaml`.

Why: the stub module holds signatures and stable forms; fixtures already exist. Edit only those three files. Keep gate green. No allocation, no std float methods, checked ops only.

Next: read module doc, spec, common helpers, and an existing replay test, then write failing tests.
Read dual.rs, spec/dual.yaml, common replay helpers, cd::mul, Float, and the fixture rows. Stable forms are in the module doc; route P uses cd::mul on Signature::DUAL.
Writing tests/dual.rs and src/dual.rs next, then spec status, then cargo test and the gate.
Wrote src/dual.rs (stable forms, checked ops), tests/dual.rs (replay counts and route P), and set spec status to implemented. Next: rustfmt, cargo test --test dual, clippy.
- 2026-12-01T09:33:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:34:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:35:38Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:36:38Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:37:38Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:38:38Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:39:39Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:41:09Z launcher: no commit for 60 s; 541 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:42:09Z launcher: no commit for 60 s; 601 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md.
- 2026-12-01T09:44:39Z launcher: no commit for 60 s; 751 s elapsed. Files changed so far: docs/worker-notes/demand-f07d1174b8b845eb9351f541ecb1addc.md, spec/dual.yaml, src/dual.rs, tests/dual.rs.
