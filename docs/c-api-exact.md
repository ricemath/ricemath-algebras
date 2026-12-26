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
| `rm_algebras_bracketing_length` | `n`, `out` (one `size_t`) | none | Step count `2n - 1` of a bracketing of `n` factors. `n` = 0 is `INVALID_INPUT`. |
| `rm_algebras_check_expression` | `steps`, `input_count`, `stack` (one `size_t`) | none | Checks a postfix expression and gives its stack size. A bad step is `INVALID_INPUT` with field `steps`. |
| `rm_algebras_left_bracketing`, `rm_algebras_right_bracketing`, `rm_algebras_balanced_bracketing` | `n`, `out` (`int32_t` step codes), `out_len`, `written` | none | One bracketing of `n` factors. Use `rm_algebras_bracketing_length` for the size of `out`. |
| `rm_algebras_bracketing_count` | `n`, `out` (one `uint64_t`) | none | Catalan number of `n` factors. `n` = 0 or an overflow is `NO_VALUE`. |
| `rm_algebras_next_bracketing` | `word`, `word_len`, `more` | none | Replaces `word` by the next bracketing. `more` is 0 for the last one. |
| `rm_algebras_conj_interval` | `sig`, `a`, `out` | same as `a` | Interval conjugate. |
| `rm_algebras_associator_interval` | `sig`, `a`, `b`, `c`, `out` | product of three units | Interval associator `(a b) c - a (b c)`. |
| `rm_algebras_evaluate_interval` | `sig`, `steps`, `inputs` (`input_count` elements, one after the other), `out` | depends on the steps | Interval bound of a postfix expression. The stack is inside the call. An inverse of a norm interval that holds 0 is `NO_VALUE`. |
| `rm_algebras_product_all_orders_interval` | `sig`, `factors` (`factor_count` elements, one after the other), `out` | product of the units | Interval bound over every bracketing. |
| `rm_algebras_quaternion_mul` | `a`, `b`, `out` (four doubles each) | product of the units | Fast quaternion product. |
| `rm_algebras_octonion_mul` | `a`, `b`, `out` (eight doubles each) | product of the units | Fast octonion product. |
| `rm_algebras_split_octonion_mul` | `a`, `b`, `out` (eight doubles each) | product of the units | Fast split-octonion product. |

A step of an expression is one `int32_t`: `k >= 0` is input `k`; -1 is `Mul`, -2 `Add`, -3 `Sub`, -4 `Neg`, -5 `Conj`, -6 `Inv`. Only `double` exists for these functions, as for the other interval functions: `RmAlgebrasInterval` holds doubles, so there is no `float` export.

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

## Rotations, uncertainty and octonion tables

Each function returns 0 or an error code and fills `detail` (may be NULL), as the rest of the library.
A quaternion is `(w, x, y, z)`; angles are in radians; a rotation covariance is 3 by 3 (9 doubles, row by row, rad^2).

| Function | Inputs | Result |
|---|---|---|
| `rm_algebras_rotate` | unit `q`, vector `v` | rotated vector (3) |
| `rm_algebras_rotation_to_matrix` | unit `q` | matrix (9) |
| `rm_algebras_from_axis_angle` | axis (3), angle | quaternion (4) |
| `rm_algebras_angle_between` | `a`, `b` | angle |
| `rm_algebras_slerp` | `a`, `b`, `t` | quaternion (4) |
| `rm_algebras_rotation_from_matrix` | `matrix` (9, row by row) | quaternion (4) |
| `rm_algebras_to_axis_angle` | `q` (4) | `axis` (3) and `angle` (1, radians) |
| `rm_algebras_from_rotation_vector` | `vector` (3; the length is the angle) | quaternion (4) |
| `rm_algebras_to_rotation_vector` | `q` (4) | vector (3) |
| `rm_algebras_from_euler` | `angles` (3, radians), `order` (0 to 11) | quaternion (4) |
| `rm_algebras_to_euler` | `q` (4), `order` (0 to 11) | `angles` (3) and `gimbal` (`int32`: 1 at gimbal lock) |
| `rm_algebras_mean_rotation` | `quaternions` (4n), `weights` (n), `n` (at most 64) | quaternion (4) |
| `rm_algebras_rotate_u` | `q`, `cq`, `v`, `cv` | vector (3), covariance (9) |
| `rm_algebras_compose_u` | `a`, `ca`, `b`, `cb` | quaternion, covariance |
| `rm_algebras_inverse_rotation_u` | `q`, `cq` | quaternion, covariance |
| `rm_algebras_mul_u` | signature, `a`, `cov_a`, `b`, `cov_b` | product, covariance (dim*dim) |
| `rm_algebras_associator_exact` | `sig`, `a`, `b`, `c`, `out` (`1 << sig_len` fractions) | product of the three units | Exact `(a b) c - a (b c)`. A part that does not fit in 128 bits is `NO_VALUE`. |
| `rm_algebras_inverse_exact` | `sig`, `a`, `out` | inverse of the unit of `a` | Exact inverse. A zero norm is `NO_VALUE`. |
| `rm_algebras_div_right_exact` | `sig`, `a`, `b`, `out` | unit of `a` per unit of `b` | Exact `a inverse(b)`. A zero norm of `b` is `NO_VALUE`. |
| `rm_algebras_div_left_exact` | `sig`, `a`, `b`, `out` | unit of `a` per unit of `b` | Exact `inverse(b) a`. A zero norm of `b` is `NO_VALUE`. |
| `rm_algebras_zero_divisor_quartic` | `v` (16 fractions), `v_len`, `out` (one fraction) | fourth power of the unit of `v` | Exact quartic of a sedenion. It is 0 for a zero divisor. Another length is `INVALID_INPUT`. |
| `rm_algebras_left_determinant` | `v` (16 fractions), `v_len`, `out` (one fraction) | 16th power of the unit of `v` | Exact determinant of the left multiplication matrix of a sedenion. |
| `rm_algebras_div_right_u` | `sig`, `a`, `cov_a`, `b`, `cov_b`, `out`, `cov_out` (doubles) | unit of `a` per unit of `b`, and its square | Right quotient with covariance (`dim * dim` numbers, row by row). A zero norm of `b` is `NO_VALUE`. |
| `rm_algebras_div_left_u` | as `rm_algebras_div_right_u` | as `rm_algebras_div_right_u` | Left quotient with covariance. |
| `rm_algebras_evaluate_u` | `sig`, `steps`, `inputs` (`input_count * dim` doubles), `covs` (`input_count * dim * dim`), `input_count`, `out`, `cov_out` | unit of the result, and its square | Value and covariance of a postfix expression. The step codes are the codes of `rm_algebras_check_expression`. |
| `rm_algebras_octonion_table_product` | table 0 or 1, `i`, `j` | sign, index |

Example: a rotation with uncertainty.

```c
double q[4] = {1, 0, 0, 0}, cq[9] = {0}, v[3] = {1, 0, 0}, cv[9] = {0}, y[3], c[9];
int32_t code = rm_algebras_rotate_u(q, cq, v, cv, y, c, NULL);
/* code 0, y = (1, 0, 0), c all 0 */
```

## Not yet in C

Not in the C library, with the reason: surds with a radicand (`Surd<D>`) and expressions
(`expression`, `evaluate_u`) need a step-list type that has no stable C layout; the other `_u`
functions (`norm_u`, `inverse_u`, `div_*_u`, `exp_u`, `ln_u`) and the sedenion zero-divisor
functions (which re-export the matrix functions already in C) are not written yet.

The Euler `order` is a number: 0 `xyz`, 1 `xzy`, 2 `yxz`, 3 `yzx`, 4 `zxy`, 5 `zyx`, 6 `xyx`, 7 `xzx`, 8 `yxy`, 9 `yzy`, 10 `zxz`, 11 `zyz`. Any other number gives `INVALID_INPUT` with the field `order`. The conversions have no `float` form and no `_u` form: the C library has no `float` rotation export, and the Rust functions have no uncertainty form. Every size is fixed, so no function for a length is needed.
