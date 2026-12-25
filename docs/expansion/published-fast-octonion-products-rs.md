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
**28 multiplications**. Additions in this code: 24 for the sums of `b` (the paper's count), 36 before
and after the 8 products and 32 for the rest; the total is the paper's 92 within the way that
sums of `x` are counted (this note does not claim more than the paper: the code was not tuned to
92). Halvings: 24 (three per result part, because `c_k / 8` is not made in the integers). A
halving of an odd integer is an error (`NoValue`); it cannot occur when the result part `B1 x`
is an integer, which it is for integer input.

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

## Benchmark (`cargo run --release --example bench_split28`, nanoseconds per product, best of 12 blocks)

Three runs on the same machine (noise is about 10 to 20 percent between runs):

| type | `cd::mul` | 48 products | 28 products |
|---|---|---|---|
| f64 | 894 to 942 | 269 to 334 | 200 to 237 |
| i64 | 832 to 1024 | 203 to 258 | 180 to 207 |
| Ratio, small parts (3/7 ..) | 40000 to 48000 | 47000 to 53000 | 69000 to 75000 |
| Ratio, parts of 101/103 size | 69000 to 74000 | 77000 to 80000 | 139000 to 142000 |

Result: the 28-product version is 12 to 30 percent faster than the 48-product version for `f64`
and `i64` (more than 10 percent in each run for `f64`; for `i64` once only 2 percent, in one run
of three), and about 4 times faster than `cd::mul`. For `Ratio` it is slower: a `Ratio` addition
(a gcd of two `i128`) costs about as much as a multiplication, and the method has more additions.
The task expected the opposite for the number types where a multiplication is dear; with `Ratio`
of `i128` parts that is not the case. `BigRatio` with numerators of 10 and 50 words is not a
`Scalar` of this crate (`fast` works on `Scalar`), so it was not measured; nothing is claimed
for it. Rows for numerators of 1, 10 and 50 machine words are therefore **not** measured, only
the two sizes of `Ratio` above. The product is public because it is more than 10 percent faster
for `f64`.

Rounding: in `f32` and `f64` the error of the 28-product version is larger than that of
`cd::mul` (sums before the products and a division of the sums by 8; both are exact in binary
floating point, but the sums lose low bits).
