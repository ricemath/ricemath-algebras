# Worker notes ALGEBRAS-HYPER-BIG-FRACTIONS
- Plan: feature `exact` (alloc); src/big/{mod,int,ratio}.rs (BigInt, BigRatio); trait ExactScalar + *_exact fns in src/exact_scalar.rs.
- Fixture big.tsv from tools/oracle/gen_big.py (Python ints), MANIFEST line; test tests/big.rs under cfg(feature=exact); gate runs --features exact.
- 2026-12-23T02:11:48Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-b85c12f88bcb40bd99beab7c9ff7d7ae.md.
- written src/big, exact_scalar, gen_big.py; next: compile, tests/big.rs, src/big/tests.rs, gate.sh, spec
