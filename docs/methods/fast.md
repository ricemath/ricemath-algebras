# Methods of the fast product functions of src/fast.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## quaternion_mul

**What it calculates:** the quaternion product `a b` with 12 multiplications.

**Equation:** `(a, b)(c, d) = (a c + g d* b, d a + b c*)`.

**Steps the code does:** treats the quaternion as a pair of complex numbers and uses the doubling product with gamma -1; each complex product uses 3 multiplications (`k1 = c (a + b)`, `k2 = a (d - c)`, `k3 = b (c + d)`, `re = k1 - k3`, `im = k1 + k2`); all operations are checked.

**Range and errors:** Range: a partial sum can overflow where `cd::mul` does not. The rounding error is larger than that of `cd::mul`. Errors: InvalidInput for a wrong length, a non-finite coefficient or a short `out`; NoValue for overflow.

**Source:** none read; the 3-multiplication complex product is written here and tested against `cd::mul`.

## octonion_mul

**What it calculates:** the octonion product `a b` with 48 multiplications.

**Equation:** `(a, b)(c, d) = (a c + g d* b, d a + b c*)`.

**Steps the code does:** splits both octonions into two quaternion halves; the doubling product with gamma -1 needs 4 quaternion products of 12 multiplications each; sums and conjugates are checked.

**Range and errors:** Range and errors as `quaternion_mul`, with 8 coefficients.

**Source:** none read; written here and tested against `cd::mul`.

## split_octonion_mul

**What it calculates:** the split octonion product `a b` with 48 multiplications.

**Equation:** `(a, b)(c, d) = (a c + g d* b, d a + b c*)`.

**Steps the code does:** as `octonion_mul`, with gamma +1 at the top level, so the term `d* b` enters with a plus sign.

**Range and errors:** Range and errors as `quaternion_mul`, with 8 coefficients.

**Source:** none read; written here and tested against `cd::mul`.

## split_octonion_mul_28

**What it calculates:** the split octonion product `a b` with 28 multiplications, 92 additions or subtractions and 24 halvings.

**Equation:** the same product as `split_octonion_mul`: `(a, b)(c, d) = (a c + g d* b, d a + b c*)` with gamma +1.

**Steps the code does:** forms sums and differences of the halves of both operands, does 28 products in blocks, adds corrections, then halves the sums. The table is in `docs/expansion/published-fast-octonion-products-rs.md`.

**Range and errors:** Range and errors as `split_octonion_mul`. A partial sum can overflow where `cd::mul` does not. An odd integer partial sum that the method halves is an error.

**Source:** Cariow, Cariowa, Kubsik, arXiv:1503.01058, section 3, equations (3) to (7) (abstract: 28 multiplications and 92 additions); the table mapping to `Signature::SPLIT_OCTONION` is in `docs/expansion/published-fast-octonion-products-rs.md`; tested against `cd::mul`.
