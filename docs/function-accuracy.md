# Accuracy of each function

This page holds the measured accuracy of the 55 functions of `ricemath-algebras`. The README links here.

The measurements come from [`docs/validation-report.json`](validation-report.json):

- Exact is the count `equal_o` of successful integer rows equal to the reference. Error rows are not counted.
- A float cell shows `worst_o / max_k`. `worst_o` is the largest measured component error in units of `eps * scale_i`. `max_k` is the largest row bound factor.
- Each row is checked against its own `k`, not against the column maximum.
- These are test-row measurements. They are not a bound for all inputs.
- An em dash means that the report has no measurements for that type.

| Function | Returns or writes and note (units) | Main inputs and stated range (units) | Exact equal | f64 error / bound | f32 error / bound |
|---|---|---|---:|---:|---:|
| `associator` | `(a b) c - a (b c)` in `out` (1) Parentheses define the operation. | `sig`, elements `a`, `b`, `c` (1); i64, f32, f64; n coefficients | 26 | 0.499 / 512 | 0.560 / 512 |
| `basis_product` | Sign and basis index (1) `e_i e_j = sign e_(i xor j)`; sign may be zero. | `sig`, indices `i`, `j` (1); Basis indices < sig.dim() | 285 | — | — |
| `commutator` | `a b - b a` in `out` (1) Measures failure to commute. | `sig`, elements `a`, `b` (1); i64, f32, f64; n coefficients | 26 | 0.871 / 256 | 0.916 / 256 |
| `conj` | Conjugate `a*` in `out` (1) Negates every non-real coefficient. | `sig`, element `a` (1); i64, f32, f64; n coefficients | 52 | 0.000 / 16 | 0.000 / 16 |
| `cross7` | Seven-dimensional cross product (1) Imaginary part of their pure-octonion product. | Seven-component vectors `u`, `v` (1); i64, f32, f64; two 7-vectors | 10 | — | — |
| `div_left` | `inverse(b) a` in `out` (1) Uses the inverse on the left. | `sig`, elements `a`, `b` (1); f32, f64; N(b) nonzero | — | 0.513 / 512 | 0.377 / 512 |
| `div_right` | `a inverse(b)` in `out` (1) Multiplication order matters. | `sig`, elements `a`, `b` (1); f32, f64; N(b) nonzero | — | 0.513 / 512 | 0.383 / 512 |
| `dual_atan` | `[atan(a), b/(1+a^2)]` (rad, 1) Scales the derivative for large `a`. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 0.709 / 16 | 0.741 / 16 |
| `dual_cos` | `[cos(a), -b sin(a)]` (1) Forward-mode cosine. | Dual `[a, b]` (1; angle `a` in rad); f32, f64; [a, b] | — | 0.719 / 16 | 0.529 / 16 |
| `dual_cosh` | `[cosh(a), b sinh(a)]` (1) Forward-mode hyperbolic cosine. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 1.118 / 16 | 0.562 / 16 |
| `dual_powf` | `[a^p, b p a^(p-1)]` (1) Requires `a > 0`. | Dual `[a, b]`, exponent `p` (1); f32, f64; [a, b]; a > 0; finite p | — | 0.666 / 16 | 1.279 / 16 |
| `dual_sin` | `[sin(a), b cos(a)]` (1) Forward-mode sine. | Dual `[a, b]` (1; angle `a` in rad); f32, f64; [a, b] | — | 0.754 / 16 | 0.534 / 16 |
| `dual_sinh` | `[sinh(a), b cosh(a)]` (1) Forward-mode hyperbolic sine. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 0.659 / 16 | 0.368 / 16 |
| `dual_sqrt` | `[sqrt(a), b/(2 sqrt(a))]` (1) Requires `a > 0`, including when `b = 0`. | Dual `[a, b]` (1); f32, f64; [a, b]; a > 0 | — | 0.569 / 16 | 0.251 / 16 |
| `dual_tan` | `[tan(a), b (1+tan(a)^2)]` (1) Forward-mode tangent. | Dual `[a, b]` (1; angle `a` in rad); f32, f64; [a, b] | — | 0.710 / 16 | 0.507 / 16 |
| `dual_tanh` | `[tanh(a), b sech(a)^2]` (1) Uses a stable derivative form. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 1.898 / 16 | 0.868 / 16 |
| `exp` | Exponential in `out` (1) Elliptic, hyperbolic and null vector branches. | `sig`, element `a` (1); f32, f64; any signature | — | 1.036 / 16 | 0.587 / 16 |
| `from_null_basis` | Split-complex coefficients (1) Half-sum and half-difference. | Idempotent coordinates `p` (1); f32, f64; 2 null coordinates | — | 0.000 / 16 | 0.273 / 16 |
| `inverse` | `a* / N(a)` in `out` (1) Power-of-two scaling; requires nonzero norm. | `sig`, element `a` (1); f32, f64; N(a) nonzero | — | 0.675 / 256 | 0.617 / 256 |
| `is_alternative` | Whether both alternative laws hold (1) Exact linearized associator test. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_associative` | Whether `(a b) c = a (b c)` (1) Exact basis test for all elements. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_commutative` | Whether `a b = b a` (1) Exact basis test for all elements. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_composition` | Whether `N(a b) = N(a) N(b)` (1) Exact coefficient test of the norm identity. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_flexible` | Whether `(a b) a = a (b a)` (1) Exact linearized associator test. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `left_mul_matrix` | Matrix of `x -> a x` in `out` (1) Row-major; needs `n*n` output entries. | `sig`, element `a` (1); i64, f32, f64; output >= n * n | 12 | — | — |
| `ln` | Principal logarithm in `out` (1) Domain depends on the vector norm. | `sig`, element `a` (1); f32, f64; logarithm domain above | — | 1.318 / 16 | 1.005 / 16 |
| `mul` | Product `a b` in `out` (1) Checked Cayley-Dickson doubling rule. | `sig`, elements `a`, `b` (1); i64, f32, f64; n coefficients | 52 | 1.255 / 128 | 1.175 / 128 |
| `norm` | Quadratic norm `N(a) = a a*` (1) May be zero or negative; not a Euclidean length. | `sig`, element `a` (1); i64, f32, f64; n coefficients | 52 | 0.972 / 128 | 1.157 / 128 |
| `powf` | `exp(p ln(a))` in `out` (1) Uses the logarithm domain even for integer `p`. | `sig`, element `a`, exponent `p` (1); f32, f64; finite p; logarithm domain above | — | 0.668 / 16 | 0.593 / 16 |
| `right_mul_matrix` | Matrix of `x -> x a` in `out` (1) Row-major; needs `n*n` output entries. | `sig`, element `a` (1); i64, f32, f64; output >= n * n | 12 | — | — |
| `split_from_polar` | Split-complex `[z_0, z_1]` (1) `rho >= 0`; uses cosh and sinh. | Radius `rho` (1), hyperbolic angle `phi` (rad); f32, f64; rho >= 0; finite phi | — | 0.977 / 16 | 0.859 / 16 |
| `split_polar` | `[rho, phi]` (1, rad) Requires the right sector `z_0 > abs(z_1)`. | Split-complex `z` (1); f32, f64; z0 > abs(z1) | — | 0.950 / 16 | 0.763 / 16 |
| `split_quaternion_from_matrix` | Split-quaternion coefficients (1) Inverts the matrix representation. | Real matrix entries `m` (1); f32, f64; 4 row-major entries | — | 0.000 / 16 | 0.268 / 16 |
| `split_quaternion_kind` | Kind code (1) `1` elliptic, `0` parabolic, `-1` hyperbolic, from the vector norm. | Split-quaternion `q` (1); i64, f32, f64; 4 coefficients | 15 | 0.000 / 16 | 0.000 / 16 |
| `split_quaternion_to_matrix` | Real matrix entries (1) Row-major; preserves products and maps norm to determinant. | Split-quaternion `q` (1); i64, f32, f64; 4 coefficients | 15 | 0.000 / 16 | 0.911 / 16 |
| `to_null_basis` | Idempotent coordinates `[z_0+z_1, z_0-z_1]` (1) Products are component-wise in this basis. | Split-complex `z` (1); i64, f32, f64; 2 coefficients | 8 | 0.000 / 16 | 0.000 / 16 |

The second table shows the 19 module functions that were added after the first table.

| Function | Result and method | Inputs and range | Exact | f64 | f32 |
|---|---|---|---:|---:|---:|
| `moufang_left` | Left Moufang identity defect (1); `division` module | finite n-component Scalar slices | 10 | — | — |
| `moufang_right` | Right Moufang identity defect (1); `division` module | finite n-component Scalar slices | 10 | — | — |
| `moufang_middle` | Middle Moufang identity defect (1); `division` module | finite n-component Scalar slices | 10 | — | — |
| `dual_asin` | Inverse sine and forward derivative; abs(a) < 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 1.000 / 16 | 0.261 / 16 |
| `dual_acos` | Inverse cosine and forward derivative; abs(a) < 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 1.000 / 16 | 0.810 / 16 |
| `dual_asinh` | Inverse hyperbolic sine and derivative; finite a (1); `dual` module | finite [a,b], Float; domain at left | — | 0.745 / 16 | 0.280 / 16 |
| `dual_acosh` | Inverse hyperbolic cosine and derivative; a > 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 0.866 / 16 | 0.342 / 16 |
| `dual_atanh` | Inverse hyperbolic tangent and derivative; abs(a) < 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 1.000 / 16 | 0.250 / 16 |
| `dual_exp_m1` | Exponential minus one and derivative; finite a (1); `dual` module | finite [a,b], Float; domain at left | — | 0.970 / 16 | 0.640 / 16 |
| `dual_ln_1p` | Logarithm of one plus input and derivative; a > -1 (1); `dual` module | finite [a,b], Float; domain at left | — | 0.800 / 16 | 0.250 / 16 |
| `sin` | Element sine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 0.250 / 16 | 0.223 / 16 |
| `cos` | Element cosine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 0.916 / 16 | 0.534 / 16 |
| `sinh` | Element hyperbolic sine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 0.250 / 16 | 0.109 / 16 |
| `cosh` | Element hyperbolic cosine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 1.000 / 16 | 0.295 / 16 |
| `split_sqrt` | Principal split square root; z0 >= abs(z1) (1); `split_complex` module | finite two-component Float array | — | 0.943 / 16 | 0.564 / 16 |
| `split_sin` | Split sine via circular addition formula (1); `split_complex` module | finite two-component Float array | — | 0.763 / 16 | 0.675 / 16 |
| `split_cos` | Split cosine via circular addition formula (1); `split_complex` module | finite two-component Float array | — | 0.909 / 16 | 0.993 / 16 |
| `two_term_zero_divisors` | Total ordered two-term basis pairs; writes available slots (1); `matrix` module | valid signature; finite n-component Scalar operands (predicate) or caller pair capacity (search) | 18 | — | — |
| `is_zero_divisor_pair` | Whether nonzero operands have ordered product zero (1); `matrix` module | valid signature; finite n-component Scalar operands (predicate) or caller pair capacity (search) | 6 | — | — |

