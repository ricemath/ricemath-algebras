# ricemath-algebras, for C: exact values, bounds and fast products

Header: `ricemath_algebras_exact.h` (it includes `ricemath_algebras.h`). The library is built with the
feature `exact`, which is on by default in `capi/Cargo.toml`. Every function returns 0 or a code with
a kind and an argument position, and takes `RmAlgebrasErrorDetail *detail` last (NULL is allowed).
A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`.

Types:

- `RmAlgebrasRatio`: `{ num, den }`, two 128-bit parts (`__int128`). Results are in lowest terms, `den > 0`.
- `RmAlgebrasInterval`: `{ lo, hi }`, two finite doubles, `lo <= hi`.
- A big fraction goes in and out as decimal text `p/q` (or `p`) in a caller buffer. The needed size, with
  the 0 byte, is written to `*needed`. If `out_cap < *needed` the buffer is not filled and `out[0]` is 0.

| Function | Inputs | Unit of the result | Result |
|---|---|---|---|
| `rm_algebras_ratio_new` | `x` (fraction) | same as `x` | `x` in lowest terms. `den` 0 is `INVALID_INPUT`. |
| `rm_algebras_ratio_inverse` | `x` | inverse of the unit of `x` | `1/x`, exact. Zero is `NO_VALUE`. |
| `rm_algebras_exact_mul` | `sig`, `a`, `b`, `out` (`1 << sig_len` fractions) | product of the units | Exact product. Overflow of 128 bits is `NO_VALUE`. |
| `rm_algebras_exact_conj` | `sig`, `a`, `out` | same as `a` | Exact conjugate. |
| `rm_algebras_exact_norm` | `sig`, `a`, `out` (one fraction) | square of the unit of `a` | Exact norm. |
| `rm_algebras_big_ratio_normalize` | `x` text, `out`, `out_cap`, `needed` | same as `x` | `p/q` in lowest terms, any size. |
| `rm_algebras_big_ratio_quotient` | `x`, `y` text, `out`, `out_cap`, `needed` | unit of `x` per unit of `y` | `x/y`, exact. `y` = 0 is `NO_VALUE`. |
| `rm_algebras_interval_mul` | `sig`, `a`, `b`, `out` (intervals) | product of the units | Interval that holds the product of any elements of `a` and `b`. |
| `rm_algebras_interval_inverse` | `sig`, `a`, `out` | inverse of the unit of `a` | Interval inverse. A norm interval that holds 0 is `NO_VALUE`. |
| `rm_algebras_interval_norm` | `sig`, `a`, `out` (one interval) | square of the unit of `a` | Interval norm. |
| `rm_algebras_quaternion_mul` | `a`, `b`, `out` (four doubles each) | product of the units | Fast quaternion product. |
| `rm_algebras_octonion_mul` | `a`, `b`, `out` (eight doubles each) | product of the units | Fast octonion product. |
| `rm_algebras_split_octonion_mul` | `a`, `b`, `out` (eight doubles each) | product of the units | Fast split-octonion product. |

The tests are `capi/tests/exact.c` (run by `tools/gate.sh` with the address and undefined-behaviour
sanitizers) and the unit tests in `capi/src/hyper.rs`.

## Examples

An exact inverse of -3/2:

```c
RmAlgebrasRatio x = {-6, 4}, r;
int32_t code = rm_algebras_ratio_inverse(&x, &r, NULL); /* code 0, r = -2/3 */
```

A bound over every bracketing: the interval norm of a quaternion whose four parts are each in [1, 2]
holds every norm that the exact parts can give:

```c
const int8_t sig[2] = {-1, -1};
const RmAlgebrasInterval a[4] = {{1, 2}, {1, 2}, {1, 2}, {1, 2}};
RmAlgebrasInterval n;
int32_t code = rm_algebras_interval_norm(sig, 2, a, 4, &n, NULL); /* n.lo <= 4, n.hi >= 16 */
```

A big fraction in text, with its size:

```c
char buf[64]; size_t needed;
int32_t code = rm_algebras_big_ratio_quotient("1", "3/9", buf, sizeof buf, &needed, NULL);
/* code 0, buf = "3/1", needed = 4 */
```

## Not yet in C

These modules of the Rust core are not in the C library yet: surds with a radicand (`Surd<D>`),
expressions (`expression`), the `_u` uncertainty functions, octonion tables, sedenion zero divisors
and the rotation functions (`rotation`, `uncertainty`). The rotation example with uncertainty is
missing for this reason.
