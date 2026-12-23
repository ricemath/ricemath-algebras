# Worker notes ALGEBRAS-HYPER-BIG-FRACTIONS
- Plan: feature `exact` (alloc); src/big/{mod,int,ratio}.rs (BigInt, BigRatio); trait ExactScalar + *_exact fns in src/exact_scalar.rs.
- Fixture big.tsv from tools/oracle/gen_big.py (Python ints), MANIFEST line; test tests/big.rs under cfg(feature=exact); gate runs --features exact.
