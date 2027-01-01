I will inspect the existing number-form index and C generator before implementing the requested forms.
I will preserve existing signatures, fixtures, and error handling, and generate new wrappers rather than hand-writing each.
I will update downstream header coverage exclusions only where needed and run focused checks; the full gate is reserved for merge tests.
- 2027-01-01T02:29:03Z launcher: no commit for 65 s; 126 s elapsed. Files changed so far: docs/worker-notes/demand-e844bea84f044d4eb23eedab3e885dd9.md.
Implemented the initial generated C boundary with checked integer/ratio conversion and bounded stack buffers; next I will compile and add regression coverage.
Added focused C-form regression tests and launched them through mw-test; correcting generator idempotence and header-consumer exclusions before lint validation.
- 2027-01-01T02:33:00Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: capi/README.md, capi/include/number_forms.inc, capi/include/ricemath_algebras.h, capi/src/lib.rs, capi/src/number_forms.rs, capi/tests/number_forms.rs, docs/c-api.md, docs/worker-notes/demand-e844bea84f044d4eb23eedab3e885dd9.md, tests/api_names.rs, tools/gate.d/12-number-forms.sh, tools/gen_c_number_forms.py, tools/gen_capi.py.
Five focused C-form tests pass (0.30 seconds). mw-test selected zero Rust tests, so I used the explicit cargo package/test command. Added downstream generator exclusions and reused the existing fixed-buffer sizes to cover fixed arrays safely.
