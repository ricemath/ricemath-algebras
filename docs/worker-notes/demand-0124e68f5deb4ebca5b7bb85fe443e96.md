plan: write src/large.rs (mul_large etc), tests/large.rs, docs. Start 13:29:38
- 2026-12-25T13:31:05Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0124e68f5deb4ebca5b7bb85fe443e96.md.
- 2026-12-25T13:32:05Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-0124e68f5deb4ebca5b7bb85fe443e96.md.
- design: src/large.rs, trait LargeScalar (sealed, half), recursion crec over interleaved complex pairs, counter threaded as &mut u64 (Scalar is sealed, so no counting type); unit test in src compares count.
- src/large.rs written, unit test (fast==direct N<=256, count==measured) passes. next: clippy, tests/large.rs, oracle fixture, docs, bench
- tests/large.rs + gen_large.py + fixture done; measured f64 err/(eps*scale): direct 1.20, fast 0.50 (N=8..1024). next: bench example, spec/large.yaml, docs, PLAN/CHANGELOG/PROVENANCE, lang README lines
- spec/large.yaml, bench_large, fixture rows for all fns, clippy clean, tests pass. DIRECT_MAX=4 (bench: fast faster from N=4; fewer mults from N=8). next: docs/pages/functions.md, docs/expansion note, PLAN/CHANGELOG/PROVENANCE, README, lang READMEs 'Not in this language', check_pages
- docs/expansion, functions.md, changelog, provenance done; running broad cargo test
- 2026-12-25T13:39:11Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: CHANGELOG.md, PROVENANCE.md, docs/expansion/large-dimension-fast-product.md, docs/pages/functions.md, docs/worker-notes/demand-0124e68f5deb4ebca5b7bb85fe443e96.md, examples/bench_large.rs, spec/large.yaml, src/large.rs, src/lib.rs, tests/fixtures/MANIFEST, tests/fixtures/large.tsv, tests/large.rs.
