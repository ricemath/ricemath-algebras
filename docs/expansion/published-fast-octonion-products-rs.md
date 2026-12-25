# Published fast octonion and split-octonion products (Rust)

Row: ALGEBRAS-PUBLISHED-FAST-OCTONION-PRODUCTS-RS. Code: `fast::split_octonion_mul_28` and
`fast::split_octonion_mul_28_counted` in `src/fast.rs`. Tests: `tests/fast_split28.rs`.
Benchmark: `examples/bench_split28.rs`.

## Papers

| Paper | Read | Result |
|---|---|---|
| A. Cariow, G. Cariowa, B. Kubsik, *An algorithm for multiplication of split-octonions*, arXiv:1503.01058 (`docs/sources/cariow-split-octonions-1503.01058.pdf`) | yes | 28 multiplications, 92 additions; implemented |
| A. Cariow, G. Cariowa, J. Knapinski, *Derivation of a low multiplicative complexity algorithm for multiplying hyperbolic octonions*, arXiv:1502.06250 (`docs/sources/cariow-hyperbolic-octonions-1502.06250.pdf`) | yes | 26 multiplications, 92 additions; not implemented (below) |
| A. Cariow, G. Cariowa, *Algorithm for multiplying two octonions*, Radioelectronics and Communications Systems 55 (2012) 464-473, doi 10.3103/S0735272712100056 | no (not open) | left out |

The list of citations in the task named "A. Cariow, G. Cariowa" as authors of arXiv:1503.01058;
the file names the authors Cariow, Cariowa and Kubsik. The counts of the abstracts (28 and 92; 26
and 92) match the task text. In both papers the schoolbook count is 64 multiplications and 56
additions.

## Split octonions (arXiv:1503.01058)

Table of the paper (section 2), rows `e_i`, columns `e_j`, product `e_i e_j`; the paper computes
`y = B(b) x` for `o3 = o1 o2` with `x` the parts of `o1` and `b` the parts of `o2`. Squares:
`e1^2 = e2^2 = e3^2 = -1`, `e4^2 = .. = e7^2 = +1`: the signature `(-1,-1,-1,+1,+1,+1,+1)`, which is
`Signature::SPLIT_OCTONION` here. A search over the signed permutations of the units (done with
a script that is not kept; the result is checked by `tests/fast_split28.rs`) shows that the
table is the table of `cd::mul` for `SPLIT_OCTONION` after the map `e_i -> e_i` for `i` = 0 to 4
and `e_i -> -e_i` for `i` = 5, 6, 7 (192 such maps exist; the code uses this one). So the code
negates the parts 5, 6, 7 of both inputs and of the result; this costs no multiplication.
`OctonionTable` is not needed: the table of the paper is not an orientation of the Fano plane
with all squares -1 (it has 4 squares +1).

Method: `B = B1 + 2 M0` with `B1 = [[A4, B4], [B4, A4]]` and `M0` with 12 non-zero entries (`-b_j`
at the positions of `SPARSE` in `src/fast.rs`). `B1` factors with the Hadamard matrix `H2` into
two 4 by 4 parts `E4 = A4 + B4` and `F4 = A4 - B4`; each splits into a symmetric block part that
needs 4 products and a first-row part with 4 products (`b4, b1, b2, b3`). The count is
8 (products with `c_0 .. c_7 / 8`) + 4 + 4 (first rows of `E4`, `F4`) + 12 (sparse part) =
**28 multiplications**, checked by `split_octonion_mul_28_counted` (the count of the run, not of
a formula). The paper counts 92 additions; this note did not recount the additions of the code
(the code does not aim at 92). The code does 24 halvings: `c_k / 8` is not formed in the
integers; the sums are divided by 8 at the end. A halving of an odd integer is an error
(`NoValue`); it cannot occur for integer input, because `B1 x` is then an integer.

## Hyperbolic octonions (arXiv:1502.06250)

The table of the paper (Table 1 and the formulas for `y_0 .. y_7`) has `e1, e2, e3` with square -1
and `eps4 .. eps7` with square +1, so the signature of the squares is again
`(-1,-1,-1,+1,+1,+1,+1)`. It is **not** the algebra of `SPLIT_OCTONION`: the search for a signed
permutation of the units that maps the table of the formulas to the table of `cd::mul` finds none
(the same search finds 192 for the split-octonion table above). The reason is
visible in the table: `e1 (e1 eps4) = e1 eps5 = eps4` but `(e1 e1) eps4 = -eps4`, so the algebra
is not alternative, and no `cd` algebra of this crate has that property. The 26-multiplication
product cannot be tested against `cd::mul` and is not added. It is a fact of the paper's table,
not of the crate; a product for that algebra would need a new algebra type, which is outside the
row.

## Tests

`tests/fast_split28.rs`: all 64 pairs of units and 300 fixed pairs (a generator in the test, no
fixture file) equal `cd::mul` exactly over `i64` and `Ratio`; the counted call gives 28 for `i64`
and `f64`.

## Benchmark (`cargo run --release --example bench_split28`)

Nanoseconds per product. The three methods run in turn in each of 40 rounds and the table shows
the smallest block time of each; the machine is shared, so single numbers move by 10 to 30
percent between runs. Two complete runs (the first two of three; the third did not finish in
the time of the session):

| type | `cd::mul` | 48 products | 28 products | 28 against 48 |
|---|---|---|---|---|
| f64 | 998 / 896 | 284 / 205 | 228 / 175 | 25 / 17 percent faster |
| i64 | 693 / 643 | 97 / 102 | 116 / 118 | 17 / 13 percent slower |
| Ratio 3/7 .. | 34540 / 34266 | 42297 / 45151 | 53697 / 59675 | 21 / 24 percent slower |
| Ratio 101/103 .. | 55007 | 69400 | 114648 | 40 percent slower |

Earlier runs of a first version of the program (not interleaved, kept out of the table) gave
the 28-product version faster for `i64` in some runs and slower in others; the interleaved runs
settle it as slower. An `i64` multiplication costs about as much as an addition, so 28 products
with more additions and 24 halvings do not win; a `Ratio` addition (a gcd of two `i128`) costs
about as much as a multiplication.

Result: the 28-product version is more than 10 percent faster than the 48-product version for
`f64` only, so the product is public, and its document text says that it is for `f64` (and
`f32`, not measured) and not for `i64` or `Ratio`. It is about 4 times faster than `cd::mul` for
`f64`, but the 48-product `fast::split_octonion_mul` is already 3 to 4 times faster.
`BigRatio` with numerators of 10 and 50 words is not a `Scalar` of this crate (`fast` works on
`Scalar`), so it was not measured and the rows for numerators of 1, 10 and 50 machine words are
**not** in this note; nothing is claimed for them. The expectation of the task (a gain for the
exact types) is not shown by the numbers for `Ratio` of `i128` parts.

Rounding: in `f32` and `f64` the error of the 28-product version is larger than that of
`cd::mul` (sums before the products; the division by 8 is exact in binary floating point).
