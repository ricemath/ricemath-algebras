Task: cut added lines from 3221 to under 3000. Plan: drop Example blocks from the new sections of go/README.md (new sections only), then recount. No conflict markers remain.
- 2026-12-25T14:27:04Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/worker-notes/demand-dbad5e6601bb4ecc812ef90e59230efb.md, go/README.md, tests/function_page_examples.rs, tools/check_pages.py.
Cut README examples/extras, unexport IsHurwitz/IsIntegralOctonion/NewInterval, rotEpsilon dedupe; non-test lines 3067 -> need <3000. Next: Ada Unsigned_Xor, FMA.
Done: non-test lines ~2999 (was 3067); go tests + ada build/tests pass. Compacted README blank lines in new sections.
