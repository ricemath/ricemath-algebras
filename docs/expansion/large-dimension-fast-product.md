# Large-dimension fast product (Rust module `large`)

Task: ALGEBRAS-LARGE-DIMENSION-FAST-PRODUCT-RS. Later tasks for other languages read this page.

## Signatures

All functions are in `ricemath_algebras::large` (not at the crate root). `N` is a power of 2 from
2 to 4096; `gammas` has `log2 N` values, each -1 or +1, level 1 first (as in `Signature`). The
coefficient types are `i64`, `f32` and `f64` (the sealed trait `LargeScalar`: `Scalar` plus an
exact halving; an odd `i64` to halve is `NoValue`).

```rust
pub fn large_work_len(n: usize) -> usize                      // 0 when n is not valid
pub fn mul_large<S: LargeScalar>(gammas: &[i8], a: &[S], b: &[S], out: &mut [S], work: &mut [S]) -> Result<(), Error>
pub fn mul_large_fast<S: LargeScalar>(gammas: &[i8], a: &[S], b: &[S], out: &mut [S], work: &mut [S]) -> Result<(), Error>
pub fn mul_large_direct<S: Scalar>(gammas: &[i8], a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>
pub fn conj_large<S: Scalar>(gammas: &[i8], a: &[S], out: &mut [S]) -> Result<(), Error>
pub fn norm_large<S: Scalar>(gammas: &[i8], a: &[S]) -> Result<S, Error>
pub fn large_fast_multiplication_count(gammas: &[i8]) -> Result<u64, Error>
pub fn large_multiplication_count(gammas: &[i8]) -> Result<u64, Error>
```

`mul_large_fast` always uses the fast method; `mul_large` uses the direct sum for `N <= 4`
(the change point, below). `work` holds at least `large_work_len(N)` values (28656 for N = 4096);
its content is not defined after a call. Errors: `InvalidInput` for a bad `gammas` (empty, more
than 12, a value not -1 or +1; the names of the arguments are `gammas`, `a`, `b`, `out`, `work`)
and `NoValue` for an overflow, a non-finite float or an odd integer to halve.

## Method

The equations of the task text (Lemley, arXiv 2609.11588v5, Proposition 2.4, Theorem 3.3 and
Corollary 3.4; `read: via` this task) were written as code. Real parts and the pairing give
`p q - <X, Y>`, `p Y` and `q X`; the commutator part `C_n` takes two calls of level `n - 1`
(one call, with complex values, at the first level with `m = -1`). Values below that level are
complex numbers (interleaved pairs in the work slice) with 3 real multiplications per product
(derived). The recursion depth is at most 12; nothing is allocated. Every equation of the task
text agreed with the exact tests; no conflict was found.

## Measured multiplications (all gammas -1)

The measured count (a counter inside the code, unit test of `src/large.rs`) equals
`large_fast_multiplication_count` for N = 2 to 256 with all -1, all +1, alternating and random
gammas. N = 16: 178 (direct 256); 64: 1258 (4096); 512: 16906 (262144); 4096: 190474. This is
lower than the counts of the task text (240, 1536, 19200) because the products with the zero
part 0 of the inputs of each level are not done.

## Change point

`examples/bench_large.rs` (release build, f64, one core, one run; the time changes by run):

| N | direct ns | fast ns | direct mults | fast mults |
|---|---|---|---|---|
| 2 | 27 | 28 | 4 | 4 |
| 4 | 170 | 102 | 16 | 16 |
| 8 | 789 | 421 | 64 | 58 |
| 16 | 3345 | 762 | 256 | 178 |
| 64 | 134409 | 7937 | 4096 | 1258 |
| 512 | 12909561 | 138042 | 262144 | 16906 |
| 4096 | 687248364 | 1354471 | 16777216 | 190474 |

The fast form is faster from N = 4 and has fewer multiplications from N = 8, so `mul_large` calls
the direct sum for `N <= 4` only (the task text said 16; the measurement did not support it).
The direct sum of this module computes a sign for every pair, which makes it slower than `cd::mul`.

## Measured accuracy (f64)

Error in units of `eps * scale`, `scale_i` = the sum of `|a_j b_k|` of output component `i`.
Inputs: integers up to 3e7 divided by 2^25 (exact reference: the `i64` direct product), N = 8 to
1024, all gammas -1, 3 seeds, random signs. Measured maximum: direct 1.20, fast 0.50. The test
(`tests/large.rs`) asserts 4 for the direct and 16 for the fast form. These are measured bounds
for random data, not proven ones: the sums before the products can make the error larger for
data with a large common part (as for `fast::quaternion_mul`).

## Left out, with the reason

- Uncertainty versions (`_u`, `_propagate`): the first-order rule of a product needs all `N x N`
  partial derivatives; no `N log N` rule is known for them, so a version would use `N^2` memory
  and time and defeat the purpose.
- Separate `_f32` functions: the functions are generic over `f32` and `f64`.
- `capi/`: not done. Go, Ada, JavaScript (`large` in `wasm/js`) and Excel (`ALGEBRAS.LARGE_*`) have the seven
  functions and `large_work_len` now (task ALGEBRAS-LARGE-DIMENSION-FAST-PRODUCT-NATIVE-PORTS). The language pages need no
  `Not in this language` change (those lines exist for crate-root functions only; these functions are not at the root).
- Gammas of 0 (degenerate algebras): the method divides by `r * r = m`; a gamma of 0 is an error.
- Integer inputs that are very large: a partial sum can overflow `i64` although the result fits.
