# Math::RiceMath::Algebras, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

`Math::RiceMath::Algebras` is the Perl module of `ricemath-algebras`. It is written in pure Perl. It needs no compiler, no Rust and no C library.

## Install

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Algebras
```

The CPAN page is at <https://metacpan.org/pod/Math::RiceMath::Algebras>.

You can also use the module from a checkout of this repository, as described below.

- Perl 5.20 or later.
- Any platform where Perl runs. The module uses only core Perl modules. The tests run on Linux.
- The tests need `Test2::V0`. The library itself needs nothing extra.

Run a program straight from the checkout, from the repository root:

```sh
perl -Iperl/lib your_program.pl
```

Or install it with the usual MakeMaker steps, from the `perl/` folder:

```sh
perl Makefile.PL
make
make test
make install
```

The import line names each function you use. The module exports nothing by default:

```perl
use Math::RiceMath::Algebras qw(Signature mul inverse);
```

## Quick start

This program multiplies the quaternions `i` and `j`. The result is `k`:

```perl
use strict;
use warnings;
use Math::RiceMath::Algebras qw(Signature mul);

my $q = Signature()->QUATERNION;
my @product = (0) x 4;
mul( $q, [ 0, 1, 0, 0 ], [ 0, 0, 1, 0 ], \@product );
print "i * j = [@product]\n";
```

```text
i * j = [0 0 0 1]
```

This program asks for the inverse of zero. The call throws an error object, and `eval` catches it:

```perl
use strict;
use warnings;
use Math::RiceMath::Algebras qw(Signature inverse);

my $q = Signature()->QUATERNION;
my @out = (0) x 4;
my $ok = eval { inverse( $q, [ 0, 0, 0, 0 ], \@out ); 1 };
if ( !$ok ) {
    my $error = $@;
    print ref($error), ': ', $error->message, "\n";
}
```

```text
Math::RiceMath::Algebras::Error::NoValue: no value: the element is 0
```

A signature object picks the algebra. An element is an array reference with `dim` numbers, real coefficient first. Functions that return an element write it into an array reference that you pass as `out`. Angles are in radians. All coefficients have no unit.

## Functions

Each name links to its section. `sig` is a signature object. `out` is an array reference that you own. It must hold at least `dim` slots (`dim * dim` for a matrix). A function that writes `out` returns no value. Do not rely on the content of `out` after an exception.

| Function | Arguments (optional final `t`) | Result |
|---|---|---|
| [`Signature`](#signature) | none | Signature class name; use `Signature()->QUATERNION` or `Signature()->new(\@gammas)` |
| [`scalar_type`](#scalar_type) | kind: `i64`, `f32`, or `f64` | Checked scalar object |
| [`invalid`](#invalid) | argument name, reason strings | `Error::InvalidInput` object; does not throw until `->throw` |
| [`no_value`](#no_value) | reason string | `Error::NoValue` object; does not throw until `->throw` |
| [`fit`](#fit) | scalar value or `undef` | Value, or throws `NoValue` for `undef` |
| [`basis_product`](#basis_product) | sig, i, j (basis indices) | `[sign, index]` for the basis product |
| [`mul`](#mul) | sig, a, b, out | Writes `a b` |
| [`conj`](#conj) | sig, a, out | Writes conjugate `a*` |
| [`norm`](#norm) | sig, a | Quadratic norm (may be zero or negative), not its square root |
| [`inverse`](#inverse) | sig, a, out | Writes `a*/N(a)`; requires nonzero norm |
| [`div_right`](#div_right) | sig, a, b, out | Writes `a inverse(b)` |
| [`div_left`](#div_left) | sig, a, b, out | Writes `inverse(b) a` |
| [`commutator`](#commutator) | sig, a, b, out | Writes `a b - b a` |
| [`associator`](#associator) | sig, a, b, c, out | Writes `(a b) c - a (b c)` |
| [`moufang_left`](#moufang_left) | sig, x, y, z, out | Writes `z (x (z y)) - ((z x) z) y` |
| [`moufang_right`](#moufang_right) | sig, x, y, z, out | Writes `x (z (y z)) - ((x z) y) z` |
| [`moufang_middle`](#moufang_middle) | sig, x, y, z, out | Writes `(z x) (y z) - (z (x y)) z` |
| [`exp`](#exp) | sig, a, out | Writes element exponential |
| [`ln`](#ln) | sig, a, out | Writes principal logarithm in its real domain |
| [`powf`](#powf) | sig, a, p, out | Writes `exp(p ln(a))`, with logarithm domain even at `p=0` |
| [`sin`](#sin) | sig, a, out | Writes element sine |
| [`cos`](#cos) | sig, a, out | Writes element cosine |
| [`sinh`](#sinh) | sig, a, out | Writes element hyperbolic sine |
| [`cosh`](#cosh) | sig, a, out | Writes element hyperbolic cosine |
| [`dual_sin`](#dual_sin) | x = `[a,b]` | `[sin(a), b cos(a)]` |
| [`dual_cos`](#dual_cos) | x = `[a,b]` | `[cos(a), -b sin(a)]` |
| [`dual_tan`](#dual_tan) | x = `[a,b]` | `[tan(a), b (1+tan(a)^2)]`; excludes poles |
| [`dual_sinh`](#dual_sinh) | x = `[a,b]` | `[sinh(a), b cosh(a)]` |
| [`dual_cosh`](#dual_cosh) | x = `[a,b]` | `[cosh(a), b sinh(a)]` |
| [`dual_tanh`](#dual_tanh) | x = `[a,b]` | `[tanh(a), b sech(a)^2]` |
| [`dual_atan`](#dual_atan) | x = `[a,b]` | `[atan(a), b/(1+a^2)]` |
| [`dual_sqrt`](#dual_sqrt) | x = `[a,b]`, a > 0 | `[sqrt(a), b/(2 sqrt(a))]` |
| [`dual_powf`](#dual_powf) | x = `[a,b]`, p; a > 0 | `[a^p, b p a^(p-1)]` |
| [`dual_asin`](#dual_asin) | x = `[a,b]`, abs(a) < 1 | `[asin(a), b/sqrt(1-a^2)]` |
| [`dual_acos`](#dual_acos) | x = `[a,b]`, abs(a) < 1 | `[acos(a), -b/sqrt(1-a^2)]` |
| [`dual_asinh`](#dual_asinh) | x = `[a,b]` | `[asinh(a), b/sqrt(1+a^2)]` |
| [`dual_acosh`](#dual_acosh) | x = `[a,b]`, a > 1 | `[acosh(a), b/sqrt(a^2-1)]` |
| [`dual_atanh`](#dual_atanh) | x = `[a,b]`, abs(a) < 1 | `[atanh(a), b/(1-a^2)]` |
| [`dual_exp_m1`](#dual_exp_m1) | x = `[a,b]` | `[exp(a)-1, b exp(a)]`, stable near zero |
| [`dual_ln_1p`](#dual_ln_1p) | x = `[a,b]`, a > -1 | `[ln(1+a), b/(1+a)]`, stable near zero |
| [`left_mul_matrix`](#left_mul_matrix) | sig, a, out | Writes row-major matrix of `x -> a x` |
| [`right_mul_matrix`](#right_mul_matrix) | sig, a, out | Writes row-major matrix of `x -> x a` |
| [`cross7`](#cross7) | u, v (seven coefficients each) | Seven-component imaginary octonion product |
| [`is_zero_divisor_pair`](#is_zero_divisor_pair) | sig, a, b | Boolean: both nonzero and ordered product exactly zero |
| [`two_term_zero_divisors`](#two_term_zero_divisors) | sig, out | Total count; writes `[i,j,s,k,l,t]` entries into available slots; truncated output still returns full count |
| [`derivation_matrix`](#derivation_matrix) | a, b | An 8 by 8 array ref; column j holds D(e_j) |
| [`is_derivation`](#is_derivation) | m | 1 when the rule holds on all 64 basis pairs, else 0. |
| [`derivation_defect`](#derivation_defect) | m | The largest absolute gap of the derivation rule, as a double; 0 for a derivation. |
| [`is_automorphism`](#is_automorphism) | m | 1 when the rule holds on all 64 basis pairs, else 0. |
| [`automorphism_defect`](#automorphism_defect) | m | The largest absolute gap of the automorphism rule, as a double; 0 for an automorphism. |
| [`derivation_basis`](#derivation_basis) | (none) | An array ref of 14 matrices D(e_i, e_j) for the pairs (1,2) to (1,7), (2,3) to (2,7) and (4,5) to (4,7). |
| [`automorphism_from_triple`](#automorphism_from_triple) | u | The 8 by 8 matrix of the automorphism. |
| [`automorphism_from_triple_float`](#automorphism_from_triple_float) | u, tol | The 8 by 8 matrix of doubles. |
| [`exp_derivation`](#exp_derivation) | d | The list (matrix, defect): the matrix exp(d) and the measured automorphism defect. |
| [`triality_matrices`](#triality_matrices) | u | An array ref of the matrices L, R and B = L R. |
| [`triality_identity_holds`](#triality_identity_holds) | u, x, y | 1 when both sides are equal, else 0. |
| [`is_hurwitz`](#is_hurwitz) | x (4 doubled coordinates) | 1 or 0. |
| [`is_integral_octonion`](#is_integral_octonion) | order, x (8 doubled coordinates) | 1 or 0. |
| [`hurwitz_mul`](#hurwitz_mul) | a, b | An array ref of 4 doubled coordinates. |
| [`hurwitz_norm`](#hurwitz_norm) | a | The norm. |
| [`integral_octonion_mul`](#integral_octonion_mul) | order, a, b | An array ref of 8 doubled coordinates. |
| [`octonion_norm`](#octonion_norm) | order, a | The norm. |
| [`hurwitz_count`](#hurwitz_count) | n | A count. |
| [`octonion_count`](#octonion_count) | n | A count. |
| [`hurwitz_for_each`](#hurwitz_for_each) | n, callback | Nothing; the callback gets an array ref of 4 doubled coordinates. |
| [`octonion_for_each`](#octonion_for_each) | order, n, callback | Nothing; the callback gets an array ref of 8 doubled coordinates. |
| [`hurwitz_unit`](#hurwitz_unit) | index | An array ref of 4 doubled coordinates. |
| [`octonion_unit`](#octonion_unit) | order, index | An array ref of 8 doubled coordinates. |
| [`hurwitz_nearest`](#hurwitz_nearest) | p (4 numbers, units) | An array ref of 4 doubled coordinates. |
| [`hurwitz_nearest_exact`](#hurwitz_nearest_exact) | p (4 fractions) | An array ref of 4 doubled coordinates. |
| [`octonion_nearest`](#octonion_nearest) | order, p (8 numbers, units) | An array ref of 8 doubled coordinates. |
| [`octonion_nearest_exact`](#octonion_nearest_exact) | order, p (8 fractions) | An array ref of 8 doubled coordinates. |
| [`hurwitz_div_rem_right`](#hurwitz_div_rem_right) | a, b | The list (q, r) of array refs of doubled coordinates. |
| [`hurwitz_div_rem_left`](#hurwitz_div_rem_left) | a, b | The list (q, r). |
| [`octonion_div_rem_right`](#octonion_div_rem_right) | order, a, b | The list (q, r) of array refs of doubled coordinates. |
| [`octonion_div_rem_left`](#octonion_div_rem_left) | order, a, b | The list (q, r). |
| [`two_term_zero_divisor_count`](#two_term_zero_divisor_count) | levels | The list (elements, planes), as counts: 16 dimensions give 84 and 42, 32 give 588 and 294, 64 give 3036 and 1518. |
| [`two_term_zero_divisor_planes`](#two_term_zero_divisor_planes) | levels, out | The number of planes |
| [`zero_divisor_work_len`](#zero_divisor_work_len) | levels | The integer dim times dim. |
| [`large_work_len`](#large_work_len) | n | The integer work length; 0 when `n` is not a power of 2 from 2 to 4096. |
| [`mul_large`](#mul_large) | gammas, a, b | An array ref of N numbers. |
| [`mul_large_fast`](#mul_large_fast) | gammas, a, b | An array ref of N numbers. |
| [`mul_large_direct`](#mul_large_direct) | gammas, a, b | An array ref of N numbers. |
| [`conj_large`](#conj_large) | gammas, a | An array ref of N numbers. |
| [`norm_large`](#norm_large) | gammas, a | A number. |
| [`large_fast_multiplication_count`](#large_fast_multiplication_count) | gammas | An integer. |
| [`large_multiplication_count`](#large_multiplication_count) | gammas | An integer. |
| [`is_zero_divisor_in`](#is_zero_divisor_in) | sig, side, v | 1 when the matrix of one-sided multiplication by v is singular, else 0 |
| [`annihilator_in`](#annihilator_in) | sig, side, v, out | The dimension of the kernel; the vectors w with v w = 0 are written into `out`. |
| [`is_zero_divisor_float_in`](#is_zero_divisor_float_in) | sig, side, v | The text `yes`, `no` or `unknown`; the first two are never wrong. |
| [`annihilator_float_in`](#annihilator_float_in) | sig, side, v, out | The dimension of the kernel; orthonormal vectors are written into `out`. |
| [`zero_divisor_from_octonions`](#zero_divisor_from_octonions) | a, b | An array ref of 16 numbers: entries 1 to 7 are a, entries 9 to 15 are b. |
| [`annihilator_angles`](#annihilator_angles) | v, u | An array ref of 4 angles in radians, smallest first, in [0, pi/2]. |
| [`is_commutative`](#is_commutative) | sig | Boolean: all elements commute |
| [`is_associative`](#is_associative) | sig | Boolean: all elements associate |
| [`is_alternative`](#is_alternative) | sig | Boolean: both alternative laws hold |
| [`is_flexible`](#is_flexible) | sig | Boolean: flexible law holds |
| [`is_composition`](#is_composition) | sig | Boolean: norm is multiplicative |
| [`split_polar`](#split_polar) | z (two coefficients), z0 > abs(z1) | `[rho, phi]` in the right sector |
| [`split_from_polar`](#split_from_polar) | rho >= 0, phi | `[rho cosh(phi), rho sinh(phi)]` |
| [`to_null_basis`](#to_null_basis) | z = `[a,b]` | `[a+b, a-b]` |
| [`from_null_basis`](#from_null_basis) | p (two null coordinates) | Half-sum and half-difference |
| [`split_sqrt`](#split_sqrt) | z in the closed right sector | Principal split-complex square root |
| [`split_sin`](#split_sin) | z (two coefficients) | Split-complex sine |
| [`split_cos`](#split_cos) | z (two coefficients) | Split-complex cosine |
| [`split_quaternion_to_matrix`](#split_quaternion_to_matrix) | q = `[r,e,h,m]` (four coefficients) | Row-major `[r+m, e+h, h-e, r-m]` |
| [`split_quaternion_from_matrix`](#split_quaternion_from_matrix) | m (four row-major entries) | Four split-quaternion coefficients; float type required |
| [`split_quaternion_kind`](#split_quaternion_kind) | q (four coefficients) | `1` elliptic, `0` parabolic, `-1` hyperbolic, from vector norm sign |
| [`surd`](#surd) | d, a, b | A surd object. `->parts` returns the two `Math::BigRat` numbers `(a, b)`. |
| [`ratio`](#ratio) | text | A `Math::BigRat` object. |
| [`mul_exact`](#mul_exact) | a, b | Nothing. The product is written into `out`. |
| [`conj_exact`](#conj_exact) | a | Nothing. The conjugate is written into `out`. |
| [`norm_exact`](#norm_exact) | a | One surd: the norm, real part of `a * conj(a)`. |
| [`inverse_exact`](#inverse_exact) | a | Nothing. The inverse is written into `out`. |
| [`div_right_exact`](#div_right_exact) | a, b | Nothing. `a inverse(b)` is written into `out`. |
| [`div_left_exact`](#div_left_exact) | a, b | Nothing. `inverse(b) a` is written into `out`. |
| [`associator_exact`](#associator_exact) | a, b, c | Nothing. `(a b) c - a (b c)` is written into `out`. |
| [`big_ratio`](#big_ratio) | numerator, denominator | A `Math::BigRat` object. |
| [`big_ratio_from_f64`](#big_ratio_from_f64) | x | A `Math::BigRat` object equal to `x`. |
| [`big_ratio_quotient`](#big_ratio_quotient) | x, y | A `Math::BigRat` object equal to x / y. |
| [`big_ratio_to_f64`](#big_ratio_to_f64) | r | A double. A value too big gives infinity. |
| [`zero_divisor_quartic`](#zero_divisor_quartic) | v | One number: the quartic form of `v`. |
| [`left_determinant`](#left_determinant) | v | One number: the determinant. |
| [`is_zero_divisor`](#is_zero_divisor) | v | 1 or 0. |
| [`is_zero_divisor_float`](#is_zero_divisor_float) | v | 1 or 0. |
| [`annihilator`](#annihilator) | v, out | The number of basis vectors; 0 when `v` is not a zero divisor. Each vector is written into `out`. |
| [`annihilator_float`](#annihilator_float) | v, out | The number of basis vectors; 0 when `v` is not a zero divisor. |
| [`zero_divisor_planes`](#zero_divisor_planes) | none | A list of `[i, j]` pairs. |
| [`rotate`](#rotate) | q, v | A list ref of 3 numbers: `v` turned by the unit quaternion `q`. |
| [`rotation_to_matrix`](#rotation_to_matrix) | q | A list ref of 9 numbers: the row-major rotation matrix. |
| [`angle_between`](#angle_between) | a, b | A number from 0 to pi. |
| [`slerp`](#slerp) | a, b, t | A list ref of 4 numbers: a unit quaternion. |
| [`from_axis_angle`](#from_axis_angle) | axis, angle | A list ref of 4 numbers: the unit quaternion w x y z. |
| [`from_rotation_vector`](#from_rotation_vector) | vector | A list ref of 4 numbers: the unit quaternion w x y z. |
| [`mul_u`](#mul_u) | sig, a, ua, b, ub, out | A list ref of dim * dim numbers: the covariance matrix of the product, row by row. One sigma, first derivative. |
| [`norm_u`](#norm_u) | sig, a, ua | A list of 2 numbers: the norm N(a), and its variance. |
| [`inverse_u`](#inverse_u) | sig, a, ua, out | A list ref of dim * dim numbers: the covariance matrix of the inverse. |
| [`div_right_u`](#div_right_u) | sig, a, ua, b, ub, out | A list ref of dim * dim numbers: the covariance matrix of the quotient. |
| [`div_left_u`](#div_left_u) | sig, a, ua, b, ub, out | A list ref of dim * dim numbers: the covariance matrix of the quotient. |
| [`evaluate_u`](#evaluate_u) | sig, steps, inputs, uncertainties, out | A list ref of dim * dim numbers: the covariance matrix of the result. |
| [`exp_u`](#exp_u) | sig, a, ua, out | A list ref of dim * dim numbers: the covariance matrix of exp(a). |
| [`ln_u`](#ln_u) | sig, a, ua, out | A list ref of dim * dim numbers: the covariance matrix of ln(a). |
| [`std_devs`](#std_devs) | cov, n | A list ref of n numbers: the square roots of the diagonal. |

### `Signature`

- **In plain words:** Picks the algebra you work in. Every other function takes a signature as its first argument.
- **Call:** `Signature()` gives the class name. Then `Signature()->QUATERNION` or `Signature()->new(\@gammas)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref of -1, 0 or 1 | none | One entry for each doubling. -1 gives complex-like, 1 split-like, 0 dual-like doubling. | 0 to 6 entries |

- **Result:** A signature object. Methods: `dim`, `levels`, `gammas`, `gamma($index)`, `weight($index)`. Constants: `REAL`, `COMPLEX`, `QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`, `SPLIT_QUATERNION`, `SPLIT_OCTONION`.
- **Errors:** `InvalidInput` when a gamma is not -1, 0 or 1, or when there are more than 6 entries. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature);

  my $q = Signature()->QUATERNION;
  print 'dim = ', $q->dim, "\n";
  my $split = Signature()->new( [ 1 ] );
  print 'dim = ', $split->dim, "\n";
  ```

  ```text
  dim = 4
  dim = 2
  ```

- **Method:** Stores the list of gammas that drives the Cayley-Dickson doubling rule.

### `scalar_type`

- **In plain words:** Picks the number type for a call: exact whole numbers, single precision or double precision.
- **Call:** `scalar_type($kind)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kind` | string | none | The number type. | `'i64'`, `'f32'` or `'f64'` |

- **Result:** A scalar object. It has `kind`, `zero`, `one`, `from_f64`, `to_f64`, `is_finite` and checked arithmetic methods.
- **Errors:** `InvalidInput` when `kind` is not one of the three names. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(scalar_type);

  my $t = scalar_type('f32');
  print $t->kind, "\n";
  ```

  ```text
  f32
  ```

- **Method:** Returns an object that holds the rules of one number type.

### `invalid`

- **In plain words:** Builds an error object for a bad argument. Use it when you write code that wraps this library.
- **Call:** `invalid($name, $reason)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | string | none | The argument that is wrong. | Any text |
  | `reason` | string | none | Why it is wrong. | Any text |

- **Result:** An `InvalidInput` object. It does not throw until you call `->throw`.
- **Errors:** It fails when None. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(invalid);

  my $ok = eval { invalid( 'a', 'too short' )->throw; 1 };
  print ref($@), ': ', $@->message, "\n";
  ```

  ```text
  Math::RiceMath::Algebras::Error::InvalidInput: invalid input a: too short
  ```

- **Method:** Builds the error object that the library itself throws.

### `no_value`

- **In plain words:** Builds an error object for a result that does not exist. Use it when you write code that wraps this library.
- **Call:** `no_value($reason)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reason` | string | none | Why there is no value. | Any text |

- **Result:** A `NoValue` object. It does not throw until you call `->throw`.
- **Errors:** It fails when None. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(no_value);

  my $ok = eval { no_value('overflow')->throw; 1 };
  print ref($@), ': ', $@->message, "\n";
  ```

  ```text
  Math::RiceMath::Algebras::Error::NoValue: no value: overflow
  ```

- **Method:** Builds the error object that the library itself throws.

### `fit`

- **In plain words:** Turns a missing value into a `NoValue` error and passes any other value through.
- **Call:** `fit($value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | number or `undef` | none | A value that may be missing. | Any |

- **Result:** The same value.
- **Errors:** `NoValue` when `value` is `undef`. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(fit);

  print fit(3.5), "\n";
  my $ok = eval { fit(undef); 1 };
  print ref($@), "\n";
  ```

  ```text
  3.5
  Math::RiceMath::Algebras::Error::NoValue
  ```

- **Method:** Passes a defined value through and throws for `undef`.

### `basis_product`

- **In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.
- **Call:** `basis_product($sig, $i, $j)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `i` | integer | none | Index of the first basis block. | 0 to `dim - 1` |
  | `j` | integer | none | Index of the second basis block. | 0 to `dim - 1` |

- **Result:** Array ref `[sign, index]`. The sign is 1, -1 or 0.
- **Errors:** `i` or `j` is outside its range (`InvalidInput`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature basis_product);

  my $q = Signature()->QUATERNION;
  my $r = basis_product( $q, 1, 2 );
  print "sign = $r->[0], index = $r->[1]\n";
  ```

  ```text
  sign = 1, index = 3
  ```

- **Method:** Follows the doubling rule block by block.

### `mul`

- **In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.
- **Call:** `mul($sig, \@a, \@b, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `b` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature mul);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  mul( $q, [ 0, 1, 0, 0 ], [ 0, 0, 1, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 1
  ```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj`

- **In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.
- **Call:** `conj($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); an `i64` part is the smallest `i64` and cannot change sign (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature conj);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  conj( $q, [ 1, 2, 3, 4 ], \@out );
  print "@out\n";
  ```

  ```text
  1 -2 -3 -4
  ```

- **Method:** Negates every coefficient except the real one.

### `norm`

- **In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.
- **Call:** `norm($sig, \@a [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** One number: the quadratic norm `a * conj(a)`, real part. It can be zero or negative in split algebras. It is not a square root.
- **Errors:** `a` has the wrong length or holds NaN or infinity (`InvalidInput`); a square or a sum gets too big (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature norm);

  my $q = Signature()->QUATERNION;
  print norm( $q, [ 1, 2, 3, 4 ] ), "\n";
  ```

  ```text
  30
  ```

- **Method:** Adds each part squared, weighted by the signature.

### `inverse`

- **In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.
- **Call:** `inverse($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input is invalid or `out` is too short (`InvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature inverse);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  inverse( $q, [ 0, 0, 0, 2 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 -0.5
  ```

- **Method:** Divides the conjugate by the norm.

### `div_right`

- **In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.
- **Call:** `div_right($sig, \@a, \@b, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `b` | array ref of numbers | none | The divisor. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature div_right);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  div_right( $q, [ 1, 2, 3, 4 ], [ 2, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0.5 1 1.5 2
  ```

- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left`

- **In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.
- **Call:** `div_left($sig, \@a, \@b, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `b` | array ref of numbers | none | The divisor. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature div_left);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  div_left( $q, [ 1, 2, 3, 4 ], [ 2, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0.5 1 1.5 2
  ```

- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator`

- **In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.
- **Call:** `commutator($sig, \@a, \@b, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `b` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature commutator);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  commutator( $q, [ 0, 1, 0, 0 ], [ 0, 0, 1, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 2
  ```

- **Method:** Computes both products and subtracts.

### `associator`

- **In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.
- **Call:** `associator($sig, \@a, \@b, \@c, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `b` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `c` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature associator);

  my $o = Signature()->OCTONION;
  my @out = (0) x 8;
  associator( $o, [ 0, 1, 0, 0, 0, 0, 0, 0 ], [ 0, 0, 1, 0, 0, 0, 0, 0 ], [ 0, 0, 0, 0, 1, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 0 0 0 0 2
  ```

- **Method:** Computes both groupings and subtracts.

### `moufang_left`

- **In plain words:** Measures how far three elements are from a Moufang identity. The result is the zero element in an alternative algebra, such as the octonions.
- **Call:** `moufang_left($sig, \@x, \@y, \@z, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `x` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `y` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `z` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when an input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature moufang_left);

  my $o = Signature()->OCTONION;
  my @out = (0) x 8;
  moufang_left( $o, [ 1, 2, 0, 0, 0, 0, 0, 0 ], [ 0, 1, 3, 0, 0, 0, 0, 0 ], [ 0, 0, 1, 1, 0, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 0 0 0 0 0
  ```

- **Method:** Computes `z (x (z y)) - ((z x) z) y` with the product of the algebra.

### `moufang_right`

- **In plain words:** Measures how far three elements are from a Moufang identity. The result is the zero element in an alternative algebra, such as the octonions.
- **Call:** `moufang_right($sig, \@x, \@y, \@z, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `x` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `y` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `z` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when an input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature moufang_right);

  my $o = Signature()->OCTONION;
  my @out = (0) x 8;
  moufang_right( $o, [ 1, 2, 0, 0, 0, 0, 0, 0 ], [ 0, 1, 3, 0, 0, 0, 0, 0 ], [ 0, 0, 1, 1, 0, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 0 0 0 0 0
  ```

- **Method:** Computes `x (z (y z)) - ((x z) y) z` with the product of the algebra.

### `moufang_middle`

- **In plain words:** Measures how far three elements are from a Moufang identity. The result is the zero element in an alternative algebra, such as the octonions.
- **Call:** `moufang_middle($sig, \@x, \@y, \@z, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `x` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `y` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `z` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when an input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature moufang_middle);

  my $o = Signature()->OCTONION;
  my @out = (0) x 8;
  moufang_middle( $o, [ 1, 2, 0, 0, 0, 0, 0, 0 ], [ 0, 1, 3, 0, 0, 0, 0, 0 ], [ 0, 0, 1, 1, 0, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 0 0 0 0 0 0 0
  ```

- **Method:** Computes `(z x) (y z) - (z (x y)) z` with the product of the algebra.

### `exp`

- **In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.
- **Call:** `exp($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature exp);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  exp( $q, [ 1, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  2.71828182845905 0 0 0
  ```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`

- **In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.
- **Call:** `ln($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature ln);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  ln( $q, [ 2, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0.693147180559945 0 0 0
  ```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf`

- **In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.
- **Call:** `powf($sig, \@a, $p, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `p` | number | none | The power. | Finite |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `a` or `p` is invalid, or `out` is too short (`InvalidInput`); `ln` fails for `a`, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature powf);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  powf( $q, [ 4, 0, 0, 0 ], 0.5, \@out );
  print "@out\n";
  ```

  ```text
  2 0 0 0
  ```

- **Method:** Computes `exp(p * ln(a))`.

### `sin`

- **In plain words:** Gives the sine of an element, as a power series in the element. For a real element it equals the usual sine.
- **Call:** `sin($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when the input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature sin);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  sin( $q, [ 1, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0.841470984807897 0 0 0
  ```

- **Method:** Sums the power series of the sine with the product of the algebra.

### `cos`

- **In plain words:** Gives the cosine of an element, as a power series in the element. For a real element it equals the usual cosine.
- **Call:** `cos($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when the input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature cos);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  cos( $q, [ 1, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0.54030230586814 0 0 0
  ```

- **Method:** Sums the power series of the cosine with the product of the algebra.

### `sinh`

- **In plain words:** Gives the hyperbolic sine of an element, as a power series in the element. For a real element it equals the usual hyperbolic sine.
- **Call:** `sinh($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when the input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature sinh);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  sinh( $q, [ 1, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  1.1752011936438 0 0 0
  ```

- **Method:** Sums the power series of the hyperbolic sine with the product of the algebra.

### `cosh`

- **In plain words:** Gives the hyperbolic cosine of an element, as a power series in the element. For a real element it equals the usual hyperbolic cosine.
- **Call:** `cosh($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the answer. The function writes into it. | At least `$sig->dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The answer is written into `out`.
- **Errors:** `InvalidInput` when the input has the wrong length or holds NaN or infinity, or `out` is too short. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature cosh);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  cosh( $q, [ 1, 0, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  1.54308063481524 0 0 0
  ```

- **Method:** Sums the power series of the hyperbolic cosine with the product of the algebra.

### `dual_sin`

- **In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.
- **Call:** `dual_sin(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_sin);

  my $r = dual_sin( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the rule that the slope of sine is cosine.

### `dual_cos`

- **In plain words:** Gives the cosine of a number and its slope.
- **Call:** `dual_cos(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_cos);

  my $r = dual_cos( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  1 0
  ```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dual_tan`

- **In plain words:** Gives the tangent of a number and its slope.
- **Call:** `dual_tan(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; the value is not a pole of tangent |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_tan);

  my $r = dual_tan( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `dual_sinh`

- **In plain words:** Gives the hyperbolic sine of a number and its slope.
- **Call:** `dual_sinh(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_sinh);

  my $r = dual_sinh( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `dual_cosh`

- **In plain words:** Gives the hyperbolic cosine of a number and its slope.
- **Call:** `dual_cosh(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_cosh);

  my $r = dual_cosh( [ 1, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  1.54308063481524 1.1752011936438
  ```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `dual_tanh`

- **In plain words:** Gives the hyperbolic tangent of a number and its slope.
- **Call:** `dual_tanh(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_tanh);

  my $r = dual_tanh( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `dual_atan`

- **In plain words:** Gives the angle whose tangent is the number, and its slope.
- **Call:** `dual_atan(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_atan);

  my $r = dual_atan( [ 1, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0.785398163397448 0.5
  ```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `dual_sqrt`

- **In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.
- **Call:** `dual_sqrt(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; value > 0 |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_sqrt);

  my $r = dual_sqrt( [ 4, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  2 0.25
  ```

- **Method:** Uses the derivative rule of the square root function.

### `dual_powf`

- **In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.
- **Call:** `dual_powf(\@x, $p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; value > 0 |
  | `p` | number | none | The power. | Finite |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** It fails when an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_powf);

  my $r = dual_powf( [ 2, 1 ], 3 );
  print "@{$r}\n";
  ```

  ```text
  8 12
  ```

- **Method:** Uses the power rule for the slope.

### `dual_asin`

- **In plain words:** Gives the arcsine of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_asin(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; abs(value) < 1 |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_asin);

  my $r = dual_asin( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the derivative rule of the arcsine function.

### `dual_acos`

- **In plain words:** Gives the arccosine of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_acos(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; abs(value) < 1 |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_acos);

  my $r = dual_acos( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  1.5707963267949 -1
  ```

- **Method:** Uses the derivative rule of the arccosine function.

### `dual_asinh`

- **In plain words:** Gives the inverse hyperbolic sine of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_asinh(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_asinh);

  my $r = dual_asinh( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the derivative rule of the inverse hyperbolic sine function.

### `dual_acosh`

- **In plain words:** Gives the inverse hyperbolic cosine of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_acosh(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; value > 1 |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_acosh);

  my $r = dual_acosh( [ 2, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  1.31695789692482 0.577350269189626
  ```

- **Method:** Uses the derivative rule of the inverse hyperbolic cosine function.

### `dual_atanh`

- **In plain words:** Gives the inverse hyperbolic tangent of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_atanh(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; abs(value) < 1 |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_atanh);

  my $r = dual_atanh( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the derivative rule of the inverse hyperbolic tangent function.

### `dual_exp_m1`

- **In plain words:** Gives the exp(x) - 1 of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_exp_m1(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_exp_m1);

  my $r = dual_exp_m1( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the derivative rule of the exp(x) - 1 function.

### `dual_ln_1p`

- **In plain words:** Gives the ln(1 + x) of a number and its slope. Use it when you need the value and its derivative in one call.
- **Call:** `dual_ln_1p(\@x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref `[value, slope]` | none | A dual number: a value and its slope. | Two finite numbers; value > -1 |

- **Result:** New array ref `[f(value), f'(value) * slope]`, two numbers, no unit.
- **Errors:** `InvalidInput` when an input is NaN or infinity or outside the limit. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** The dual functions use native Perl floating arithmetic (double precision). There is no `f32` mode.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(dual_ln_1p);

  my $r = dual_ln_1p( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 1
  ```

- **Method:** Uses the derivative rule of the ln(1 + x) function.

### `left_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.
- **Call:** `left_mul_matrix($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the matrix. | At least `dim * dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The row-major `dim * dim` matrix is written into `out`.
- **Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature left_mul_matrix);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 16;
  left_mul_matrix( $q, [ 0, 1, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 -1 0 0 1 0 0 0 0 0 0 -1 0 0 1 0
  ```

- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the right.
- **Call:** `right_mul_matrix($sig, \@a, \@out [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `out` | array ref | none | Room for the matrix. | At least `dim * dim` slots |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** Nothing. The row-major `dim * dim` matrix is written into `out`.
- **Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature right_mul_matrix);

  my $q = Signature()->QUATERNION;
  my @out = (0) x 16;
  right_mul_matrix( $q, [ 0, 1, 0, 0 ], \@out );
  print "@out\n";
  ```

  ```text
  0 -1 0 0 1 0 0 0 0 0 0 1 0 0 -1 0
  ```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`

- **In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.
- **Call:** `cross7($u, $v [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | array ref of numbers | none | First vector. | Exactly 7 finite numbers |
  | `v` | array ref of numbers | none | Second vector. | Exactly 7 finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref of 7 numbers, no unit.
- **Errors:** `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(cross7);

  my $r = cross7( [ 1, 0, 0, 0, 0, 0, 0 ], [ 0, 1, 0, 0, 0, 0, 0 ] );
  print "@{$r}\n";
  ```

  ```text
  0 0 1 0 0 0 0
  ```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### `is_zero_divisor_pair`

- **In plain words:** Tells you whether two nonzero elements multiply to exactly zero.
- **Call:** `is_zero_divisor_pair($sig, \@a, \@b [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `a` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `b` | array ref of numbers | none | An element of the algebra. | Exactly `$sig->dim` finite numbers, real coefficient first |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** A boolean: true when both are nonzero and `a b` is exactly zero.
- **Errors:** `InvalidInput` when an input has the wrong length or holds NaN or infinity. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature is_zero_divisor_pair);

  my $s = Signature()->SPLIT_COMPLEX;
  print is_zero_divisor_pair( $s, [ 1, 1 ], [ 1, -1 ] ) ? 'yes' : 'no', "\n";
  ```

  ```text
  yes
  ```

- **Method:** Multiplies the two elements and tests for the zero element.

### `two_term_zero_divisors`

- **In plain words:** Lists pairs of two-term elements that multiply to zero in an algebra such as the sedenions.
- **Call:** `two_term_zero_divisors($sig, \@out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `out` | array ref | none | Room for entries of 6 numbers `[i, j, s, k, l, t]`. | Any size; extra entries are counted but not stored |

- **Result:** The total count of pairs. The entries that fit are written into `out`.
- **Errors:** `InvalidInput` when the signature is invalid. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature two_term_zero_divisors);

  my $s = Signature()->SEDENION;
  my @out = (0) x 12;
  print two_term_zero_divisors( $s, \@out ), "\n";
  ```

  ```text
  336
  ```

- **Method:** Searches the sums of two basis blocks for products that are zero.

### `is_commutative`

- **In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.
- **Call:** `is_commutative($sig [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** A boolean: true when all elements commute.
- **Errors:** It fails when it never fails. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature is_commutative);

  my $q = Signature()->QUATERNION;
  print is_commutative( $q ) ? 'yes' : 'no', "\n";
  ```

  ```text
  no
  ```

- **Method:** Checks every pair of basic blocks.

### `is_associative`

- **In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.
- **Call:** `is_associative($sig [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** A boolean: true when all elements associate.
- **Errors:** It fails when it never fails. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature is_associative);

  my $q = Signature()->QUATERNION;
  print is_associative( $q ) ? 'yes' : 'no', "\n";
  ```

  ```text
  yes
  ```

- **Method:** Checks every triple of basic blocks.

### `is_alternative`

- **In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.
- **Call:** `is_alternative($sig [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** A boolean: true when both alternative laws hold.
- **Errors:** It fails when it never fails. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature is_alternative);

  my $q = Signature()->QUATERNION;
  print is_alternative( $q ) ? 'yes' : 'no', "\n";
  ```

  ```text
  yes
  ```

- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible`

- **In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.
- **Call:** `is_flexible($sig [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** A boolean: true when the flexible law holds.
- **Errors:** It fails when it never fails. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature is_flexible);

  my $q = Signature()->QUATERNION;
  print is_flexible( $q ) ? 'yes' : 'no', "\n";
  ```

  ```text
  yes
  ```

- **Method:** Checks the flexible law on the basic blocks.

### `is_composition`

- **In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.
- **Call:** `is_composition($sig [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | From `Signature()`; `dim` is 1 to 64 |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** A boolean: true when the norm is multiplicative.
- **Errors:** It fails when it never fails. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature is_composition);

  my $s = Signature()->SEDENION;
  print is_composition( $s ) ? 'yes' : 'no', "\n";
  ```

  ```text
  no
  ```

- **Method:** Checks the composition law on the basic blocks.

### `split_polar`

- **In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.
- **Call:** `split_polar(\@z [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | array ref of numbers | none | A split-complex number `[x, y]`. | Two finite numbers with `x > abs(y)` |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref `[rho, phi]`: the radius (no unit) and the hyperbolic angle (no unit).
- **Errors:** `z` holds NaN or infinity (`InvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_polar);

  my $r = split_polar( [ 5, 3 ] );
  printf "%.6f %.6f\n", @{$r};
  ```

  ```text
  4.000000 0.693147
  ```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `split_from_polar`

- **In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.
- **Call:** `split_from_polar($rho, $phi [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | none | The radius. | At least 0 |
  | `phi` | number | none | The hyperbolic angle. | Finite |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref `[rho cosh(phi), rho sinh(phi)]`.
- **Errors:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`InvalidInput`); `phi` is so large that the result overflows (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_from_polar);

  my $r = split_from_polar( 4, 0.693147 );
  printf "%.4f %.4f\n", @{$r};
  ```

  ```text
  5.0000 3.0000
  ```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `to_null_basis`

- **In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.
- **Call:** `to_null_basis(\@z [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | array ref of numbers | none | A split-complex number `[a, b]`. | Two finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref `[a + b, a - b]`.
- **Errors:** `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(to_null_basis);

  my $r = to_null_basis( [ 3, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  4 2
  ```

- **Method:** Adds and subtracts the two parts.

### `from_null_basis`

- **In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.
- **Call:** `from_null_basis(\@p [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | array ref of numbers | none | The two null coordinates. | Two finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref: half the sum and half the difference.
- **Errors:** `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(from_null_basis);

  my $r = from_null_basis( [ 4, 2 ] );
  print "@{$r}\n";
  ```

  ```text
  3 1
  ```

- **Method:** Adds and subtracts the two parts, then halves them.

### `split_sqrt`

- **In plain words:** Gives the principal square root of a split-complex number in the right sector.
- **Call:** `split_sqrt(\@z [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | array ref of numbers | none | A split-complex number `[x, y]`. | Two finite numbers with `x >= abs(y)` |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref: the principal split-complex square root.
- **Errors:** `InvalidInput` when an input is NaN or infinity. `NoValue` when `z` is outside the right sector. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_sqrt);

  my $r = split_sqrt( [ 5, 3 ] );
  print "@{$r}\n";
  ```

  ```text
  2.12132034355964 0.707106781186547
  ```

- **Method:** Takes the square root of each null coordinate and converts back.

### `split_sin`

- **In plain words:** Gives the sine of a split-complex number.
- **Call:** `split_sin(\@z [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | array ref of numbers | none | A split-complex number. | Two finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref: the split-complex sine.
- **Errors:** `InvalidInput` when an input is NaN or infinity. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_sin);

  my $r = split_sin( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0 0.841470984807897
  ```

- **Method:** Uses the sine series with split-complex products.

### `split_cos`

- **In plain words:** Gives the cosine of a split-complex number.
- **Call:** `split_cos(\@z [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | array ref of numbers | none | A split-complex number. | Two finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref: the split-complex cosine.
- **Errors:** `InvalidInput` when an input is NaN or infinity. `NoValue` when a step gives no finite number. The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_cos);

  my $r = split_cos( [ 0, 1 ] );
  print "@{$r}\n";
  ```

  ```text
  0.54030230586814 0
  ```

- **Method:** Uses the cosine series with split-complex products.

### `split_quaternion_to_matrix`

- **In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.
- **Call:** `split_quaternion_to_matrix(\@q [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | array ref of numbers | none | A split quaternion `[r, e, h, m]`. | Four finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** New array ref of 4 numbers, the row-major 2 by 2 matrix `[r+m, e+h, h-e, r-m]`.
- **Errors:** `q` holds NaN or infinity (`InvalidInput`); a sum or difference gets too big for the type (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_quaternion_to_matrix);

  my $r = split_quaternion_to_matrix( [ 1, 2, 3, 4 ] );
  print "@{$r}\n";
  ```

  ```text
  5 5 1 -3
  ```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix`

- **In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.
- **Call:** `split_quaternion_from_matrix(\@m [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | array ref of numbers | none | A 2 by 2 matrix, row-major. | Four finite numbers |
  | `t` | scalar object, optional | none | The number type. | A float type (`'f32'` or `'f64'`); `'i64'` is not allowed |

- **Result:** New array ref of 4 split-quaternion coefficients.
- **Errors:** `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_quaternion_from_matrix);

  my $r = split_quaternion_from_matrix( [ 5, 5, 2, -3 ] );
  print "@{$r}\n";
  ```

  ```text
  1 1.5 3.5 4
  ```

- **Method:** Adds and subtracts matrix cells and halves them.

### `split_quaternion_kind`

- **In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.
- **Call:** `split_quaternion_kind(\@q [, $t])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | array ref of numbers | none | A split quaternion. | Four finite numbers |
  | `t` | scalar object, optional | none | The number type. It is the last argument. | `scalar_type('f64')` (default), `'f32'` or `'i64'` |

- **Result:** An integer: 1 elliptic, 0 parabolic, -1 hyperbolic, from the sign of the vector norm.
- **Errors:** `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`). The error is an object: `NoValue` has `message`; `InvalidInput` also has `name`, the argument to correct. Correct that input and call again.
- **Single precision:** Add `scalar_type('f32')` as the last argument. Each step then rounds to 32 bits. Convert your inputs with `$t->from_f64($value)` first.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(split_quaternion_kind);

  print split_quaternion_kind( [ 1, 2, 3, 4 ] ), "\n";
  ```

  ```text
  -1
  ```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `surd`

- **In plain words:** Builds an exact number a + b sqrt(D), with a and b rational. You need it for exact coefficients.
- **Call:** `surd($d, $a, $b)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The square-free number under the root. | Not 0, not 1, no square factor |
  | `a` | number or string | none | The rational part. | A fraction such as `3/4`, default 0 |
  | `b` | number or string | none | The factor of the root. | A fraction, default 0 |

- **Result:** A surd object. `->parts` returns the two `Math::BigRat` numbers `(a, b)`.
- **Errors:** It fails when: `D` is not square-free, or a part is not rational (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(surd);
  my $x = surd( 2, "1/2", 3 );
  my ( $a, $b ) = $x->parts;
  print "$a $b\n";
  ```

  ```text
  1/2 3
  ```

### `ratio`

- **In plain words:** Reads a fraction from text and gives an exact `Math::BigRat`.
- **Call:** `ratio($text)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | string or number | none | The fraction. | An integer, a fraction `p/q`, or a decimal |

- **Result:** A `Math::BigRat` object.
- **Errors:** It fails when: The text is not a finite rational number (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(ratio);
  print ratio("6/8"), "\n";
  ```

  ```text
  3/4
  ```

### `mul_exact`

- **In plain words:** Multiplies two elements with exact surd coefficients.
- **Call:** `mul_exact($sig, \@a, \@b, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The left element. | Exactly `dim` surds with the same `D` |
  | `b` | array ref of surds | none | The right element. | Exactly `dim` surds |

- **Result:** Nothing. The product is written into `out`.
- **Errors:** It fails when: An input has the wrong length or `D` differs, or `out` is too short (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd mul_exact);
  my $q = Signature()->QUATERNION;
  my @a = map { surd( 2, $_, 0 ) } 0, 1, 0, 0;
  my @b = map { surd( 2, $_, 0 ) } 0, 0, 1, 0;
  my @out = (0) x 4;
  mul_exact( $q, \@a, \@b, \@out );
  print join( " ", map { join ",", $_->parts } @out ), "\n";
  ```

  ```text
  0,0 0,0 0,0 1,0
  ```

### `conj_exact`

- **In plain words:** Flips the sign of every part of an exact element except its real part.
- **Call:** `conj_exact($sig, \@a, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The element. | Exactly `dim` surds |

- **Result:** Nothing. The conjugate is written into `out`.
- **Errors:** It fails when: An input has the wrong length or `out` is too short (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd conj_exact);
  my $c = Signature()->COMPLEX;
  my @out = (0) x 2;
  conj_exact( $c, [ surd( 2, 1, 1 ), surd( 2, 0, 3 ) ], \@out );
  print join( " ", map { join ",", $_->parts } @out ), "\n";
  ```

  ```text
  1,1 0,-3
  ```

### `norm_exact`

- **In plain words:** Tells you the exact squared size of an element.
- **Call:** `norm_exact($sig, \@a)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The element. | Exactly `dim` surds |

- **Result:** One surd: the norm, real part of `a * conj(a)`.
- **Errors:** It fails when: An input has the wrong length (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd norm_exact);
  my $c = Signature()->COMPLEX;
  my $n = norm_exact( $c, [ surd( 2, 3, 0 ), surd( 2, 4, 0 ) ] );
  print join( ",", $n->parts ), "\n";
  ```

  ```text
  25,0
  ```

### `inverse_exact`

- **In plain words:** Gives the exact inverse of an element.
- **Call:** `inverse_exact($sig, \@a, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The element. | Exactly `dim` surds; norm not 0 |

- **Result:** Nothing. The inverse is written into `out`.
- **Errors:** It fails when: An input is invalid (`InvalidInput`); the norm is 0 (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd inverse_exact);
  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  inverse_exact( $q, [ map { surd( 2, $_, 0 ) } 1, 1, 1, 1 ], \@out );
  print join( " ", map { join ",", $_->parts } @out ), "\n";
  ```

  ```text
  1/4,0 -1/4,0 -1/4,0 -1/4,0
  ```

### `div_right_exact`

- **In plain words:** Divides `a` by `b` exactly, with `b` on the right.
- **Call:** `div_right_exact($sig, \@a, \@b, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The dividend. | Exactly `dim` surds |
  | `b` | array ref of surds | none | The divisor. | Exactly `dim` surds; norm not 0 |

- **Result:** Nothing. `a inverse(b)` is written into `out`.
- **Errors:** It fails when: An input is invalid (`InvalidInput`); `b` has no inverse (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd div_right_exact);
  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  div_right_exact( $q, [ map { surd( 2, $_, 0 ) } 1, 2, 3, 4 ], [ map { surd( 2, $_, 0 ) } 2, 0, 0, 0 ], \@out );
  print join( " ", map { join ",", $_->parts } @out ), "\n";
  ```

  ```text
  1/2,0 1,0 3/2,0 2,0
  ```

### `div_left_exact`

- **In plain words:** Divides `a` by `b` exactly, with `b` on the left.
- **Call:** `div_left_exact($sig, \@a, \@b, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The dividend. | Exactly `dim` surds |
  | `b` | array ref of surds | none | The divisor. | Exactly `dim` surds; norm not 0 |

- **Result:** Nothing. `inverse(b) a` is written into `out`.
- **Errors:** It fails when: An input is invalid (`InvalidInput`); `b` has no inverse (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd div_left_exact);
  my $q = Signature()->QUATERNION;
  my @out = (0) x 4;
  div_left_exact( $q, [ map { surd( 2, $_, 0 ) } 1, 2, 3, 4 ], [ map { surd( 2, $_, 0 ) } 2, 0, 0, 0 ], \@out );
  print join( " ", map { join ",", $_->parts } @out ), "\n";
  ```

  ```text
  1/2,0 1,0 3/2,0 2,0
  ```

### `associator_exact`

- **In plain words:** Measures exactly how much three elements fail to associate.
- **Call:** `associator_exact($sig, \@a, \@b, \@c, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of surds | none | The first element. | Exactly `dim` surds |
  | `b` | array ref of surds | none | The second element. | Exactly `dim` surds |
  | `c` | array ref of surds | none | The third element. | Exactly `dim` surds |

- **Result:** Nothing. `(a b) c - a (b c)` is written into `out`.
- **Errors:** It fails when: An input has the wrong length or `out` is too short (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature surd associator_exact);
  my $o = Signature()->OCTONION;
  my $e = sub { my $i = shift; [ map { surd( 2, $_ == $i ? 1 : 0, 0 ) } 0 .. 7 ] };
  my @out = (0) x 8;
  associator_exact( $o, $e->(1), $e->(2), $e->(4), \@out );
  print join( " ", map { join ",", $_->parts } @out ), "\n";
  ```

  ```text
  0,0 0,0 0,0 0,0 0,0 0,0 0,0 2,0
  ```

### `big_ratio`

- **In plain words:** Builds an exact fraction from two decimal integer strings of any size.
- **Call:** `big_ratio($numerator [, $denominator])`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `numerator` | string | none | The top. | Decimal integer |
  | `denominator` | string | none | The bottom, default 1. | Decimal integer, not 0 |

- **Result:** A `Math::BigRat` object.
- **Errors:** It fails when: A part is not a decimal integer (`InvalidInput`); the denominator is 0 (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(big_ratio);
  print big_ratio( "10", "-4" ), "\n";
  ```

  ```text
  -5/2
  ```

### `big_ratio_from_f64`

- **In plain words:** Gives the exact fraction that a double holds.
- **Call:** `big_ratio_from_f64($x)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | A double. | Finite |

- **Result:** A `Math::BigRat` object equal to `x`.
- **Errors:** It fails when: `x` is NaN or infinite (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(big_ratio_from_f64);
  print big_ratio_from_f64(0.75), "\n";
  ```

  ```text
  3/4
  ```

### `big_ratio_quotient`

- **In plain words:** Divides two exact fractions that are given as text.
- **Call:** `big_ratio_quotient($x, $y)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | string | none | An integer or a fraction a/b. | decimal integers of any size |
  | `y` | string | none | An integer or a fraction a/b. | not 0 |

- **Result:** A `Math::BigRat` object equal to x / y.
- **Errors:** It fails when: a text is not a fraction (`InvalidInput`), or `y` is zero (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(big_ratio_quotient);
  print big_ratio_quotient( "1", "3/9" ), "\n";
  ```

  ```text
  3
  ```

### `big_ratio_to_f64`

- **In plain words:** Rounds an exact fraction to the nearest double, ties to even.
- **Call:** `big_ratio_to_f64($r)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `Math::BigRat` | none | The fraction. | Any |

- **Result:** A double. A value too big gives infinity.
- **Errors:** It fails when: None. The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(big_ratio big_ratio_to_f64);
  print big_ratio_to_f64( big_ratio( "1", "3" ) ), "\n";
  ```

  ```text
  0.333333333333333
  ```

### `zero_divisor_quartic`

- **In plain words:** Gives the quartic number that is 0 exactly when a sedenion is a zero divisor.
- **Call:** `zero_divisor_quartic(\@v)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref of integers | none | A sedenion. | 16 integers |

- **Result:** One number: the quartic form of `v`.
- **Errors:** It fails when: `v` has the wrong length or a part is not an integer (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(zero_divisor_quartic);
  print zero_divisor_quartic( [ 1, (0) x 15 ] ), "\n";
  ```

  ```text
  1
  ```

### `left_determinant`

- **In plain words:** Gives the exact determinant of the left-multiplication matrix of a sedenion.
- **Call:** `left_determinant(\@v)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref of integers | none | A sedenion. | 16 integers |

- **Result:** One number: the determinant.
- **Errors:** It fails when: `v` has the wrong length or a part is not an integer (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(left_determinant);
  print left_determinant( [ 2, (0) x 15 ] ), "\n";
  ```

  ```text
  65536
  ```

### `is_zero_divisor`

- **In plain words:** Tells you whether a nonzero sedenion with integer parts is a zero divisor.
- **Call:** `is_zero_divisor(\@v)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref of integers | none | A sedenion. | 16 integers |

- **Result:** 1 or 0.
- **Errors:** It fails when: `v` has the wrong length or a part is not an integer (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_zero_divisor);
  my @v = (0) x 16; @v[ 3, 10 ] = ( 1, 1 );
  print is_zero_divisor( \@v ) ? "yes" : "no", "\n";
  ```

  ```text
  yes
  ```

### `is_zero_divisor_float`

- **In plain words:** Tells you whether a sedenion with double parts is a zero divisor. It tests the exact value of the doubles.
- **Call:** `is_zero_divisor_float(\@v)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref of numbers | none | A sedenion. | 16 finite doubles |

- **Result:** 1 or 0.
- **Errors:** It fails when: `v` has the wrong length or a part is not finite (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_zero_divisor_float);
  my @v = (0) x 16; @v[ 3, 10 ] = ( 1.5, 1.5 );
  print is_zero_divisor_float( \@v ) ? "yes" : "no", "\n";
  ```

  ```text
  yes
  ```

### `annihilator`

- **In plain words:** Finds an exact basis of the elements that a zero divisor sends to 0.
- **Call:** `annihilator(\@v, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref of integers | none | A sedenion. | 16 integers |
  | `out` | array ref | none | Room for the basis vectors. | At least as many slots as the basis |

- **Result:** The number of basis vectors; 0 when `v` is not a zero divisor. Each vector is written into `out`.
- **Errors:** It fails when: An input is invalid or `out` is too short (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(annihilator);
  my @v = (0) x 16; @v[ 3, 10 ] = ( 1, 1 );
  my @out = (0) x 16;
  my $n = annihilator( \@v, \@out );
  print "$n\n";
  ```

  ```text
  4
  ```

### `annihilator_float`

- **In plain words:** Finds a basis of the annihilator of a double sedenion. Each entry is rounded once.
- **Call:** `annihilator_float(\@v, \@out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref of numbers | none | A sedenion. | 16 finite doubles |
  | `out` | array ref | none | Room for the basis vectors. | At least as many slots as the basis |

- **Result:** The number of basis vectors; 0 when `v` is not a zero divisor.
- **Errors:** It fails when: An input is invalid or `out` is too short (`InvalidInput`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(annihilator_float);
  my @v = (0) x 16; @v[ 3, 10 ] = ( 1, 1 );
  my @out = (0) x 16;
  my $n = annihilator_float( \@v, \@out );
  print "$n\n";
  ```

  ```text
  4
  ```

### `zero_divisor_planes`

- **In plain words:** Lists every pair of basis indices i < j for which `e_i + e_j` is a zero divisor.
- **Call:** `zero_divisor_planes()`
- **Inputs:** none
- **Result:** A list of `[i, j]` pairs.
- **Errors:** It fails when: None. The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(zero_divisor_planes);
  my @p = zero_divisor_planes();
  print scalar(@p), "\n";
  ```

  ```text
  42
  ```

### `rotate`

- **In plain words:** Turns a vector by a rotation quaternion.
- **Call:** `rotate(q, v)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | array ref of numbers | none | A rotation quaternion, w x y z; it is scaled to length 1. | 4 finite numbers, not all 0 |
  | `v` | array ref of numbers | any | The vector. | 3 finite numbers |

- **Result:** A list ref of 3 numbers: `v` turned by the unit quaternion `q`.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or the quaternion or axis is zero (`InvalidInput`), or a step overflows (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(rotate);
  print join( ' ', @{ rotate( [ 1, 0, 0, 0 ], [ 1, 2, 3 ] ) } ), "\n";
  ```

  ```text
  1 2 3
  ```

### `rotation_to_matrix`

- **In plain words:** Gives the 3 by 3 matrix of a rotation quaternion.
- **Call:** `rotation_to_matrix(q)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | array ref of numbers | none | A rotation quaternion, w x y z; it is scaled to length 1. | 4 finite numbers, not all 0 |

- **Result:** A list ref of 9 numbers: the row-major rotation matrix.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or the quaternion or axis is zero (`InvalidInput`), or a step overflows (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(rotation_to_matrix);
  print join( ' ', @{ rotation_to_matrix( [ 1, 0, 0, 0 ] ) } ), "\n";
  ```

  ```text
  1 0 0 0 1 0 0 0 1
  ```

### `angle_between`

- **In plain words:** Gives the shortest angle between two rotations, in radians.
- **Call:** `angle_between(a, b)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of numbers | none | A rotation quaternion w x y z. | 4 finite numbers, not all 0 |
  | `b` | array ref of numbers | none | A rotation quaternion w x y z. | 4 finite numbers, not all 0 |

- **Result:** A number from 0 to pi, in radians.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or a quaternion is zero (`InvalidInput`), or a step overflows (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(angle_between);
  print angle_between( [ 1, 0, 0, 0 ], [ 1, 0, 0, 0 ] ), "\n";
  ```

  ```text
  0
  ```

### `slerp`

- **In plain words:** Interpolates between two rotations along the shortest arc.
- **Call:** `slerp(a, b, t)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref of numbers | none | A rotation quaternion w x y z. | 4 finite numbers, not all 0 |
  | `b` | array ref of numbers | none | A rotation quaternion w x y z. | 4 finite numbers, not all 0 |
  | `t` | number | none | The part of the arc. | 0 to 1 |

- **Result:** A list ref of 4 numbers: a unit quaternion.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or a quaternion is zero (`InvalidInput`), or `t` is not in [0,1] (`InvalidInput`), or a step overflows (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(slerp);
  print join( ' ', @{ slerp( [ 1, 0, 0, 0 ], [ 1, 0, 0, 0 ], 0.5 ) } ), "\n";
  ```

  ```text
  1 0 0 0
  ```

### `from_axis_angle`

- **In plain words:** Builds a rotation quaternion from an axis and an angle in radians.
- **Call:** `from_axis_angle(axis, angle)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `axis` | array ref of numbers | none | The axis of the rotation; it is scaled to length 1. | 3 finite numbers, not all 0 |
  | `angle` | number | radians | The turn about the axis. | finite |

- **Result:** A list ref of 4 numbers: the unit quaternion w x y z.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or the quaternion or axis is zero (`InvalidInput`), or a step overflows (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(from_axis_angle);
  print join( ' ', @{ from_axis_angle( [ 0, 0, 1 ], 0 ) } ), "\n";
  ```

  ```text
  1 0 0 0
  ```

### `from_rotation_vector`

- **In plain words:** Builds a rotation quaternion from a rotation vector; the length of the vector is the angle in radians.
- **Call:** `from_rotation_vector(vector)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vector` | array ref of numbers | radians | The axis times the angle. | 3 finite numbers |

- **Result:** A list ref of 4 numbers: the unit quaternion w x y z.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or the quaternion or axis is zero (`InvalidInput`), or a step overflows (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(from_rotation_vector);
  print join( ' ', @{ from_rotation_vector( [ 0, 0, 0 ] ) } ), "\n";
  ```

  ```text
  1 0 0 0
  ```

### `mul_u`

- **In plain words:** Multiplies two elements and gives the covariance of the product. The product is written into `out`.
- **Call:** `mul_u(sig, a, ua, b, ub, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |
  | `b` | array ref of numbers | none | The second input element. | dim finite numbers |
  | `ub` | hash ref | same as b | The uncertainty of `b`, as `ua`. | as `ua` |
  | `out` | array ref | same as a | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of the product, row by row. One sigma, first derivative.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature mul_u std_devs);
  my $z = { std_dev => [ 0, 0, 0, 0 ] };
  my $s = { std_dev => [ 0.1, 0.1, 0.1, 0.1 ] };
  my @out = (0) x 4;
  my $q = Signature()->QUATERNION;
  my $cov = mul_u( $q, [ 1, 2, 3, 4 ], $s, [ 0, 1, 0, 0 ], $z, \@out );
  print "@out\n";
  printf "%.3f\n", $_ for @{ std_devs( $cov, 4 ) };
  ```

  ```text
  -2 1 4 -3
  0.100
  0.100
  0.100
  0.100
  ```

### `norm_u`

- **In plain words:** Gives the norm of an element and the variance of the norm.
- **Call:** `norm_u(sig, a, ua)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |

- **Result:** A list of 2 numbers: the norm N(a), and its variance.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature norm_u);
  my $z = { std_dev => [ 0, 0, 0, 0 ] };
  my $s = { std_dev => [ 0.1, 0.1, 0.1, 0.1 ] };
  my @out = (0) x 4;
  my $q = Signature()->QUATERNION;
  my ($n, $var) = norm_u( $q, [ 1, 2, 3, 4 ], $s );
  print "$n $var\n";
  ```

  ```text
  30 1.2
  ```

### `inverse_u`

- **In plain words:** Gives the inverse of an element and its covariance. The inverse is written into `out`.
- **Call:** `inverse_u(sig, a, ua, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |
  | `out` | array ref | same as a | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of the inverse.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature inverse_u std_devs);
  my $z = { std_dev => [ 0, 0, 0, 0 ] };
  my $s = { std_dev => [ 0.1, 0.1, 0.1, 0.1 ] };
  my @out = (0) x 4;
  my $q = Signature()->QUATERNION;
  my $cov = inverse_u( $q, [ 1, 2, 3, 4 ], $s, \@out );
  printf "%.4f ", $_ for @out;
  print "\n";
  printf "%.5f\n", $_ for @{ std_devs( $cov, 4 ) };
  ```

  ```text
  0.0333 -0.0667 -0.1000 -0.1333 
  0.00333
  0.00333
  0.00333
  0.00333
  ```

### `div_right_u`

- **In plain words:** Gives the right quotient a inverse(b) and its covariance. The quotient is written into `out`.
- **Call:** `div_right_u(sig, a, ua, b, ub, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |
  | `b` | array ref of numbers | none | The second input element. | dim finite numbers |
  | `ub` | hash ref | same as b | The uncertainty of `b`, as `ua`. | as `ua` |
  | `out` | array ref | same as a | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of the quotient.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature div_right_u);
  my $z = { std_dev => [ 0, 0, 0, 0 ] };
  my $s = { std_dev => [ 0.1, 0.1, 0.1, 0.1 ] };
  my @out = (0) x 4;
  my $q = Signature()->QUATERNION;
  my $cov = div_right_u( $q, [ 1, 2, 3, 4 ], $s, [ 1, 1, 0, 0 ], $z, \@out );
  print "@out\n";
  ```

  ```text
  1.5 0.5 -0.5 3.5
  ```

### `div_left_u`

- **In plain words:** Gives the left quotient inverse(b) a and its covariance. The quotient is written into `out`.
- **Call:** `div_left_u(sig, a, ua, b, ub, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |
  | `b` | array ref of numbers | none | The second input element. | dim finite numbers |
  | `ub` | hash ref | same as b | The uncertainty of `b`, as `ua`. | as `ua` |
  | `out` | array ref | same as a | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of the quotient.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature div_left_u);
  my $z = { std_dev => [ 0, 0, 0, 0 ] };
  my $s = { std_dev => [ 0.1, 0.1, 0.1, 0.1 ] };
  my @out = (0) x 4;
  my $q = Signature()->QUATERNION;
  my $cov = div_left_u( $q, [ 1, 2, 3, 4 ], $s, [ 1, 1, 0, 0 ], $z, \@out );
  print "@out\n";
  ```

  ```text
  1.5 0.5 3.5 0.5
  ```

### `evaluate_u`

- **In plain words:** Runs a stack expression on elements and gives the covariance of the result. An input that occurs twice is one variable, so `x * conj(x)` has the right uncertainty. The value is written into `out`.
- **Call:** `evaluate_u(sig, steps, inputs, uncertainties, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `steps` | array ref of strings | none | The expression: `x0`, `x1`, ... push an input; `mul`, `add`, `sub`, `neg`, `conj`, `inv` act on the stack. | the stack ends with one element |
  | `inputs` | array ref of arrays | none | The input elements. | each has dim finite numbers |
  | `uncertainties` | array ref of hash refs | same as the inputs | One `{ std_dev => [...] }` or `{ covariance => [...] }` for each input. | not negative, finite; a covariance is symmetric and positive |
  | `out` | array ref | same as the inputs | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of the result.
- **Errors:** It fails when: the expression is bad (`InvalidInput`, name `steps`), or an uncertainty is bad or missing (`InvalidInput`, name `std_dev`), or a step has no value (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature evaluate_u);
  my @out = (0) x 4;
  my $q = Signature()->QUATERNION;
  my $cov = evaluate_u( $q, [ 'x0', 'x0', 'mul' ], [ [ 1, 2, 3, 4 ] ], [ { std_dev => [ 0.1, 0.1, 0.1, 0.1 ] } ], \@out );
  print "@out\n";
  ```

  ```text
  -28 4 6 8
  ```

### `exp_u`

- **In plain words:** Gives exp(a) and its covariance (the Jacobian is a central difference). The result is written into `out`.
- **Call:** `exp_u(sig, a, ua, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |
  | `out` | array ref | same as a | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of exp(a).
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature exp_u);
  my $r = Signature()->REAL;
  my @out = (0);
  my $cov = exp_u( $r, [1], { std_dev => [0.1] }, \@out );
  printf "%.4f %.4f\n", $out[0], $cov->[0];
  ```

  ```text
  2.7183 0.0739
  ```

### `ln_u`

- **In plain words:** Gives ln(a) and its covariance (the Jacobian is a central difference). The result is written into `out`.
- **Call:** `ln_u(sig, a, ua, out)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra (a `Signature`). | a `Signature` of dimension at most 32 |
  | `a` | array ref of numbers | none | The input element. | dim finite numbers |
  | `ua` | hash ref | same as a | The uncertainty of `a`: `{ std_dev => [...] }` (one value for each component) or `{ covariance => [...] }` (dim * dim values). | not negative, finite; a covariance is symmetric and positive |
  | `out` | array ref | same as a | The array that receives the result value. | dim slots |

- **Result:** A list ref of dim * dim numbers: the covariance matrix of ln(a).
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature ln_u);
  my $r = Signature()->REAL;
  my @out = (0);
  my $cov = ln_u( $r, [2], { std_dev => [0.1] }, \@out );
  printf "%.4f %.4f\n", $out[0], $cov->[0];
  ```

  ```text
  0.6931 0.0025
  ```

### `std_devs`

- **In plain words:** Turns a covariance matrix into standard uncertainties.
- **Call:** `std_devs(cov, n)`
- **Inputs:**
  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cov` | array ref of numbers | square of the unit | A covariance matrix, row by row. | n * n values |
  | `n` | integer | none | The number of components. | at least 1 |

- **Result:** A list ref of n numbers: the square roots of the diagonal.
- **Errors:** It fails when: an input has the wrong length or is NaN or infinite (`InvalidInput`), or an uncertainty is negative, not finite, or a covariance is not symmetric and positive (`InvalidInput`, name `std_dev`), or the plain function has no value (`NoValue`). The error is an object; `InvalidInput` has `name` and `message`, `NoValue` has `message`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(std_devs);
  my $s = std_devs( [ 4, 0, 0, 9 ], 2 );
  print "@{$s}\n";
  ```

  ```text
  2 3
  ```

### Modules that are not re-exported

Import these from their own module. Each function keeps the names and errors of the Rust function.

| Module | Functions | Inputs and result |
|---|---|---|
| `Math::RiceMath::Algebras::Interval` | `interval`, `interval_point`, `mul_interval`, `conj_interval`, `norm_interval`, `inverse_interval`, `associator_interval`, `evaluate_interval`, `product_all_orders_interval`, `is_zero_interval` | Elements are lists of intervals `[lo, hi]` (doubles, no unit); the result is an interval that holds the exact value (rounded outward). |
| `Math::RiceMath::Algebras::Expression` | `expression_check`, `expression_evaluate`, `expression_parse`, `expression_write`, `left_bracketing`, `right_bracketing`, `balanced_bracketing`, `bracketing_count`, `next_bracketing` | Steps are the words `x0`, `x1`, ..., `mul`, `add`, `sub`, `neg`, `conj`, `inv`; the result is a value, a step list or a text. |
| `Math::RiceMath::Algebras::Fast` | `quaternion_mul`, `octonion_mul`, `split_octonion_mul` | Two elements and an `out` array; the product has the bits of `mul`. |
| `Math::RiceMath::Algebras::OctonionTable` | `octonion_table`, `octonion_table_cycling`, `octonion_table_doubling`, `octonion_table_product`, `octonion_table_validate`, `octonion_table_to_crate`, `octonion_table_from_crate` | A table of 7 triples of basis indices (no unit); the result is a table, a signed basis product or a checked element. |

Example: a bound over all bracketings. The product `e1 e2 e4` is `e7` or `-e7`, by the bracketing, so the bound is `[-1, 1]`.

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature);
  use Math::RiceMath::Algebras::Interval qw(interval_point product_all_orders_interval);
  my $o = Signature()->OCTONION;
  my @f = map { [ map { interval_point($_) } @{$_} ] }
      [ 0, 1, 0, 0, 0, 0, 0, 0 ], [ 0, 0, 1, 0, 0, 0, 0, 0 ], [ 0, 0, 0, 0, 1, 0, 0, 0 ];
  my @out = map { interval_point(0) } 1 .. 8;
  product_all_orders_interval( $o, \@f, \@out );
  printf "[%s, %s]\n", $out[7]->lo, $out[7]->hi;
  ```

  ```text
  [-1, 1]
  ```

Not in Perl yet: `rotate_u`, `compose_u` and `inverse_rotation_u` (the uncertainty of a rotation). Use `mul_u` on the unit quaternion for now.

### `derivation_matrix`

- **In plain words:** Builds the derivation D(x) = [[a, b], x] - 3 [a, b, x] of the octonions.
- **Call:** `derivation_matrix($a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref | none | An octonion: 8 coefficients. | Finite numbers |
  | `b` | array ref | none | An octonion: 8 coefficients. | Finite numbers |

- **Result:** An 8 by 8 array ref; column j holds D(e_j). All values are dimensionless integers.
- **Errors:** `NoValue` on i64 overflow; `InvalidInput` for a wrong length.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $d = derivation_matrix( [ 0, 1, (0) x 6 ], [ 0, 0, 1, (0) x 5 ] );
  print is_derivation($d), "\n";
  ```

  ```text
  1
  ```

- **Method:** The commutator of [a, b] with x minus 3 times the associator. Derived; read: none.

### `is_derivation`

- **In plain words:** Tests exactly whether a map obeys M(xy) = M(x)y + xM(y).
- **Call:** `is_derivation($m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | array ref | none | 8 rows of 8 numbers; `m->[i][j]` is coefficient i of the image of e_j. | Finite numbers |

- **Result:** 1 when the rule holds on all 64 basis pairs, else 0.
- **Errors:** `InvalidInput` for a bad matrix; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @m = map { [ (0) x 8 ] } 1 .. 8;
  print is_derivation( \@m ), "\n";
  ```

  ```text
  1
  ```

- **Method:** The rule is bilinear, so the basis pairs are enough. Derived; read: none.

### `derivation_defect`

- **In plain words:** Measures how far a map is from a derivation.
- **Call:** `derivation_defect($m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | array ref | none | 8 rows of 8 numbers; `m->[i][j]` is coefficient i of the image of e_j. | Finite numbers |

- **Result:** The largest absolute gap of the derivation rule, as a double; 0 for a derivation.
- **Errors:** `InvalidInput` for a bad matrix.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @m = map { [ (0) x 8 ] } 1 .. 8;
  $m[0][0] = 1;
  print derivation_defect( \@m ), "\n";
  ```

  ```text
  1
  ```

- **Method:** The largest absolute coefficient of M(xy) - M(x)y - xM(y). Derived; read: none.

### `is_automorphism`

- **In plain words:** Tests exactly whether a map obeys M(xy) = M(x)M(y).
- **Call:** `is_automorphism($m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | array ref | none | 8 rows of 8 numbers; `m->[i][j]` is coefficient i of the image of e_j. | Finite numbers |

- **Result:** 1 when the rule holds on all 64 basis pairs, else 0.
- **Errors:** `InvalidInput` for a bad matrix; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @m = map { my $i = $_; [ map { $_ == $i ? 1 : 0 } 0 .. 7 ] } 0 .. 7;
  print is_automorphism( \@m ), "\n";
  ```

  ```text
  1
  ```

- **Method:** The rule is bilinear, so the basis pairs are enough. Derived; read: none.

### `automorphism_defect`

- **In plain words:** Measures how far a map is from an automorphism.
- **Call:** `automorphism_defect($m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | array ref | none | 8 rows of 8 numbers; `m->[i][j]` is coefficient i of the image of e_j. | Finite numbers |

- **Result:** The largest absolute gap of the automorphism rule, as a double; 0 for an automorphism.
- **Errors:** `InvalidInput` for a bad matrix.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @m = map { my $i = $_; [ map { $_ == $i ? 1 : 0 } 0 .. 7 ] } 0 .. 7;
  print automorphism_defect( \@m ), "\n";
  ```

  ```text
  0
  ```

- **Method:** The largest absolute coefficient of M(xy) - M(x)M(y). Derived; read: none.

### `derivation_basis`

- **In plain words:** Gives 14 matrices that span the derivations of the octonions (the Lie algebra of G2).
- **Call:** `derivation_basis()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | none | | | | |

- **Result:** An array ref of 14 matrices D(e_i, e_j) for the pairs (1,2) to (1,7), (2,3) to (2,7) and (4,5) to (4,7).
- **Errors:** `NoValue` only on an arithmetic failure.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $b = derivation_basis();
  print scalar @{$b}, q{ }, is_derivation( $b->[0] ), "\n";
  ```

  ```text
  14 1
  ```

- **Method:** The rank 14 is proved by exact elimination in the Rust tests. Derived; read: none.

### `automorphism_from_triple`

- **In plain words:** Builds the automorphism of the octonions that sends e1, e2, e4 to a basic triple.
- **Call:** `automorphism_from_triple($u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | array ref | none | Three octonions: the images of e1, e2, e4. | Unit imaginary, at right angles; u3 also normal to u1 u2 |

- **Result:** The 8 by 8 matrix of the automorphism.
- **Errors:** `InvalidInput` when the triple is not basic; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $m = automorphism_from_triple( [ [ 0, 0, 1, (0) x 5 ], [ 0, 1, (0) x 6 ], [ (0) x 4, 1, (0) x 3 ] ] );
  print is_automorphism($m), "\n";
  ```

  ```text
  1
  ```

- **Method:** The other units are words in e1, e2, e4; they go to the same words in u. Derived; read: none.

### `automorphism_from_triple_float`

- **In plain words:** Builds the automorphism for a floating triple with a tolerance.
- **Call:** `automorphism_from_triple_float($u, $tol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | array ref | none | Three octonions. | Basic within `tol` |
  | `tol` | number | none | Bound on each gap. | Finite, not negative |

- **Result:** The 8 by 8 matrix of doubles.
- **Errors:** `InvalidInput` for a bad `tol` or a triple that is not basic within `tol`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $m = automorphism_from_triple_float( [ [ 0, 0, 1, (0) x 5 ], [ 0, 1, (0) x 6 ], [ (0) x 4, 1, (0) x 3 ] ], 1e-12 );
  print $m->[3][1], "\n";
  ```

  ```text
  0
  ```

- **Method:** The same words as the exact function, with each gap compared with `tol`. Derived; read: none.

### `exp_derivation`

- **In plain words:** Computes the exponential of a derivation: an automorphism of the octonions (a point of G2).
- **Call:** `exp_derivation($d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | array ref | none | Derivation matrix. | Finite numbers |

- **Result:** The list (matrix, defect): the matrix exp(d) and the measured automorphism defect.
- **Errors:** `InvalidInput` for a bad matrix; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @d = map { [ (0) x 8 ] } 1 .. 8;
  my ( $m, $defect ) = exp_derivation( \@d );
  print "$m->[0][0] $defect\n";
  ```

  ```text
  1 0
  ```

- **Method:** Scale by a power of 2 to norm at most 1/2, 24 Taylor terms, then repeated squaring. Derived; read: none.

### `triality_matrices`

- **In plain words:** Gives the three maps of triality: L(x) = u x, R(x) = x u and B(x) = u x u.
- **Call:** `triality_matrices($u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | array ref | none | An octonion: 8 coefficients. | Finite numbers |

- **Result:** An array ref of the matrices L, R and B = L R.
- **Errors:** `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $r = triality_matrices( [ 0, 1, (0) x 6 ] );
  print "$r->[0][1][0] $r->[2][0][0]\n";
  ```

  ```text
  1 -1
  ```

- **Method:** For a unit u the Moufang rule u(xy)u = (ux)(yu) ties the three maps together. Derived; read: none.

### `triality_identity_holds`

- **In plain words:** Tests exactly the Moufang rule u(xy)u = (ux)(yu) for three octonions.
- **Call:** `triality_identity_holds($u, $x, $y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | array ref | none | An octonion: 8 coefficients. | Finite numbers |
  | `x` | array ref | none | An octonion: 8 coefficients. | Finite numbers |
  | `y` | array ref | none | An octonion: 8 coefficients. | Finite numbers |

- **Result:** 1 when both sides are equal, else 0.
- **Errors:** `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  print triality_identity_holds( [ 1, 2, (0) x 6 ], [ 0, 1, 3, (0) x 5 ], [ 2, 0, 0, 1, (0) x 4 ] ), "\n";
  ```

  ```text
  1
  ```

- **Method:** Both sides are computed with the octonion product. Derived; read: none.

### `is_hurwitz`

- **In plain words:** Tells you whether four doubled coordinates give a Hurwitz quaternion (all even or all odd).
- **Call:** `is_hurwitz(x)`
- **Inputs:** x (4 doubled coordinates). Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** 1 or 0.
- **Errors:** `InvalidInput` for a wrong length.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print is_hurwitz([1,1,1,1]), "\n";
  ```

  ```text
  1
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `is_integral_octonion`

- **In plain words:** Tells you whether eight doubled coordinates give an integral octonion of the order.
- **Call:** `is_integral_octonion(order, x)`
- **Inputs:** order, x (8 doubled coordinates). Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** 1 or 0.
- **Errors:** `InvalidInput` for an order outside 1 to 7 or a wrong length.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print is_integral_octonion(1, [2,0,0,0,0,0,0,0]), "\n";
  ```

  ```text
  1
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_mul`

- **In plain words:** Multiplies two Hurwitz quaternions.
- **Call:** `hurwitz_mul(a, b)`
- **Inputs:** a, b. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 4 doubled coordinates.
- **Errors:** `InvalidInput` for an argument that is not Hurwitz; `NoValue` on overflow of the 64-bit integer.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print join( q{;}, @{ hurwitz_mul([2,0,0,0],[0,2,0,0]) } ), "\n";
  ```

  ```text
  0;2;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_norm`

- **In plain words:** Gives the norm of a Hurwitz quaternion, an integer.
- **Call:** `hurwitz_norm(a)`
- **Inputs:** a. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** The norm.
- **Errors:** `InvalidInput`; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print hurwitz_norm([2,0,0,0]), "\n";
  ```

  ```text
  1
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `integral_octonion_mul`

- **In plain words:** Multiplies two integral octonions of one order.
- **Call:** `integral_octonion_mul(order, a, b)`
- **Inputs:** order, a, b. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 8 doubled coordinates.
- **Errors:** `InvalidInput` for a bad order, an element outside the order or a product that is not integral; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print join( q{;}, @{ integral_octonion_mul(1, [2,0,0,0,0,0,0,0], [0,2,0,0,0,0,0,0]) } ), "\n";
  ```

  ```text
  0;2;0;0;0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_norm`

- **In plain words:** Gives the norm of an integral octonion, an integer.
- **Call:** `octonion_norm(order, a)`
- **Inputs:** order, a. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** The norm.
- **Errors:** `InvalidInput`; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print octonion_norm(1, [2,0,0,0,0,0,0,0]), "\n";
  ```

  ```text
  1
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_count`

- **In plain words:** Counts the Hurwitz quaternions of norm n: 24 times the sum of the odd divisors.
- **Call:** `hurwitz_count(n)`
- **Inputs:** n. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** A count.
- **Errors:** `InvalidInput` for n = 0; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print hurwitz_count(2), "\n";
  ```

  ```text
  24
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_count`

- **In plain words:** Counts the integral octonions of norm n: 240 times the sum of the cubes of the divisors.
- **Call:** `octonion_count(n)`
- **Inputs:** n. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** A count.
- **Errors:** `InvalidInput` for n = 0; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print octonion_count(2), "\n";
  ```

  ```text
  2160
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_for_each`

- **In plain words:** Calls the callback with each Hurwitz quaternion of norm n, in a fixed order.
- **Call:** `hurwitz_for_each(n, callback)`
- **Inputs:** n, callback. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** Nothing; the callback gets an array ref of 4 doubled coordinates.
- **Errors:** `InvalidInput` for n = 0; `NoValue` when 4 n does not fit.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  my $count = 0;
  hurwitz_for_each( 1, sub { $count++ } );
  print "$count\n";
  ```

  ```text
  24
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_for_each`

- **In plain words:** Calls the callback with each integral octonion of the order and norm n.
- **Call:** `octonion_for_each(order, n, callback)`
- **Inputs:** order, n, callback. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** Nothing; the callback gets an array ref of 8 doubled coordinates.
- **Errors:** `InvalidInput` for a bad order or n = 0; `NoValue` when 4 n does not fit.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  my $count = 0;
  octonion_for_each( 1, 1, sub { $count++ } );
  print "$count\n";
  ```

  ```text
  240
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_unit`

- **In plain words:** Gives unit number index (0 to 23) in the order of hurwitz_for_each.
- **Call:** `hurwitz_unit(index)`
- **Inputs:** index. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 4 doubled coordinates.
- **Errors:** `InvalidInput` for an index outside 0 to 23.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print scalar @{ hurwitz_unit(0) }, "\n";
  ```

  ```text
  4
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_unit`

- **In plain words:** Gives unit number index (0 to 239) in the order of octonion_for_each.
- **Call:** `octonion_unit(order, index)`
- **Inputs:** order, index. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 8 doubled coordinates.
- **Errors:** `InvalidInput` for a bad order or an index outside 0 to 239.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print scalar @{ octonion_unit( 1, 0 ) }, "\n";
  ```

  ```text
  8
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_nearest`

- **In plain words:** Gives the nearest Hurwitz quaternion to a point.
- **Call:** `hurwitz_nearest(p)`
- **Inputs:** p (4 numbers, units). Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 4 doubled coordinates.
- **Errors:** `InvalidInput` for a nonfinite coordinate; `NoValue` for a coordinate that is too large.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print join( q{;}, @{ hurwitz_nearest([0.4,0.4,0.4,0.4]) } ), "\n";
  ```

  ```text
  1;1;1;1
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_nearest_exact`

- **In plain words:** Gives the nearest Hurwitz quaternion to an exact point. Fractions are strings such as `1/3`.
- **Call:** `hurwitz_nearest_exact(p)`
- **Inputs:** p (4 fractions). Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 4 doubled coordinates.
- **Errors:** `NoValue` for a coordinate that is too large.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print join( q{;}, @{ hurwitz_nearest_exact(['1/3',0,0,0]) } ), "\n";
  ```

  ```text
  0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_nearest`

- **In plain words:** Gives the nearest integral octonion of the order to a point.
- **Call:** `octonion_nearest(order, p)`
- **Inputs:** order, p (8 numbers, units). Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 8 doubled coordinates.
- **Errors:** `InvalidInput` for a bad order or a nonfinite coordinate; `NoValue`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print join( q{;}, @{ octonion_nearest( 1, [1,0,0,0,0,0,0,0] ) } ), "\n";
  ```

  ```text
  2;0;0;0;0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_nearest_exact`

- **In plain words:** Gives the nearest integral octonion of the order to an exact point.
- **Call:** `octonion_nearest_exact(order, p)`
- **Inputs:** order, p (8 fractions). Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** An array ref of 8 doubled coordinates.
- **Errors:** `InvalidInput` for a bad order; `NoValue`.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  print join( q{;}, @{ octonion_nearest_exact( 1, ['1',0,0,0,0,0,0,0] ) } ), "\n";
  ```

  ```text
  2;0;0;0;0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_div_rem_right`

- **In plain words:** Divides with remainder: a = q b + r with N(r) <= N(b)/2.
- **Call:** `hurwitz_div_rem_right(a, b)`
- **Inputs:** a, b. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** The list (q, r) of array refs of doubled coordinates.
- **Errors:** `InvalidInput` for an argument that is not Hurwitz or b zero; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  my ( $q, $r ) = hurwitz_div_rem_right( [4,0,0,0], [2,0,0,0] );
  print join( q{;}, @{$q} ), q{|}, join( q{;}, @{$r} ), "\n";
  ```

  ```text
  4;0;0;0|0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `hurwitz_div_rem_left`

- **In plain words:** Divides with remainder on the other side: a = b q + r.
- **Call:** `hurwitz_div_rem_left(a, b)`
- **Inputs:** a, b. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** The list (q, r).
- **Errors:** `InvalidInput`; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  my ( $q, $r ) = hurwitz_div_rem_left( [4,0,0,0], [2,0,0,0] );
  print join( q{;}, @{$q} ), q{|}, join( q{;}, @{$r} ), "\n";
  ```

  ```text
  4;0;0;0|0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_div_rem_right`

- **In plain words:** Divides integral octonions with remainder: r = a - q b. **Division with remainder:** order 1, a = (14,2,0,0,0,0,0,0) and b = (4,2,0,0,0,2,0,0) give q = (6,-2,0,0,0,-2,0,0) and r = (-2,0,0,0,0,-2,0,0).
- **Call:** `octonion_div_rem_right(order, a, b)`
- **Inputs:** order, a, b. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** The list (q, r) of array refs of doubled coordinates.
- **Errors:** `InvalidInput` for a bad order, an element outside the order or b zero; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  my ( $q, $r ) = octonion_div_rem_right( 1, [14,2,0,0,0,0,0,0], [4,2,0,0,0,2,0,0] );
  print join( q{;}, @{$q} ), q{|}, join( q{;}, @{$r} ), "\n";
  ```

  ```text
  6;-2;0;0;0;-2;0;0|-2;0;0;0;0;-2;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `octonion_div_rem_left`

- **In plain words:** Divides on the other side: r = a - b q.
- **Call:** `octonion_div_rem_left(order, a, b)`
- **Inputs:** order, a, b. Integral coordinates are doubled: the value 1/2 is stored as 1. Units: a coordinate counts half units; norms and counts have no unit.
- **Result:** The list (q, r).
- **Errors:** `InvalidInput`; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left octonion_div_rem_right octonion_div_rem_left);

  my ( $q, $r ) = octonion_div_rem_left( 1, [4,0,0,0,0,0,0,0], [2,0,0,0,0,0,0,0] );
  print join( q{;}, @{$q} ), q{|}, join( q{;}, @{$r} ), "\n";
  ```

  ```text
  4;0;0;0;0;0;0;0|0;0;0;0;0;0;0;0
  ```

- **Method:** Checked 64-bit integer arithmetic. Derived from the definitions; read: none.

### `two_term_zero_divisor_count`

- **In plain words:** Counts the two-term zero divisors e_i + e_j and e_i - e_j of the standard algebra, and the planes that hold them.
- **Call:** `two_term_zero_divisor_count($levels)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | integer | none | Number of doublings. | 1 to 6 |

- **Result:** The list (elements, planes), as counts: 16 dimensions give 84 and 42, 32 give 588 and 294, 64 give 3036 and 1518.
- **Errors:** `InvalidInput` when `levels` is not 1 to 6.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my ( $e, $p ) = two_term_zero_divisor_count(5);
  print "$e $p\n";
  ```

  ```text
  588 294
  ```

- **Method:** Full enumeration of all two-term products. Derived; read: none.

### `two_term_zero_divisor_planes`

- **In plain words:** Lists the planes [i, j] that hold a two-term zero divisor (dimension 32 has 294).
- **Call:** `two_term_zero_divisor_planes($levels, \@out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | integer | none | Number of doublings. | 1 to 6 |
  | `out` | array ref | none | Room for the planes. | Any size; extra planes are counted but not stored |

- **Result:** The number of planes. The planes that fit are written into `out` as `[i, j]` with i < j.
- **Errors:** `InvalidInput` when `levels` is not 1 to 6.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @out = (0) x 3;
  print two_term_zero_divisor_planes( 5, \@out ), q{ }, join( q{,}, @{ $out[0] } ), "\n";
  ```

  ```text
  294 1,10
  ```

- **Method:** Full enumeration; a plane is listed when e_i + e_j or e_i - e_j is a zero divisor. Derived; read: none.

### `zero_divisor_work_len`

- **In plain words:** Gives 4 to the power `levels`, the work length used by the other languages.
- **Call:** `zero_divisor_work_len($levels)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | integer | none | Number of doublings. | 1 to 6 |

- **Result:** The integer dim times dim.
- **Errors:** None.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  print zero_divisor_work_len(5), "\n";
  ```

  ```text
  1024
  ```

- **Method:** A shift of 1 by twice `levels`. Derived; read: none.

### `is_zero_divisor_in`

- **In plain words:** Tests exactly whether a nonzero element of any standard algebra up to dimension 64 is a zero divisor on one side.
- **Call:** `is_zero_divisor_in($sig, $side, $v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | `dim` up to 64 |
  | `side` | string | none | `left` or `right`. | Two values |
  | `v` | array ref | none | The element. | i64 integers, length dim |

- **Result:** 1 when the matrix of one-sided multiplication by v is singular, else 0. Zero gives 0.
- **Errors:** `InvalidInput` for a wrong length or side; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $s = Signature()->standard(5);
  my @v = (0) x 32;
  @v[ 1, 10 ] = ( 1, 1 );
  print is_zero_divisor_in( $s, 'left', \@v ), "\n";
  ```

  ```text
  1
  ```

- **Method:** Fraction-free Gauss-Jordan elimination (Bareiss); each division is exact. Derived; read: none.

### `annihilator_in`

- **In plain words:** Gives an integer basis of the kernel of one-sided multiplication by v, in any dimension up to 64.
- **Call:** `annihilator_in($sig, $side, $v, \@out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | `dim` up to 64 |
  | `side` | string | none | `left` or `right`. | Two values |
  | `v` | array ref | none | The element. | i64 integers |
  | `out` | array ref | none | Room for the kernel vectors. | At least the kernel dimension |

- **Result:** The dimension of the kernel; the vectors w with v w = 0 are written into `out`.
- **Errors:** `InvalidInput` for a wrong length, side or a short `out`; `NoValue` on overflow.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $s = Signature()->standard(4);
  my @v = (0) x 16;
  @v[ 1, 10 ] = ( 1, 1 );
  my @out = (0) x 16;
  print annihilator_in( $s, 'left', \@v, \@out ), "\n";
  ```

  ```text
  4
  ```

- **Method:** The free columns of the reduced matrix give the kernel, with no fractions. Derived; read: none.

### `is_zero_divisor_float_in`

- **In plain words:** Tests with rounding whether an element of any standard algebra up to dimension 64 is a zero divisor.
- **Call:** `is_zero_divisor_float_in($sig, $side, $v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | `dim` up to 64 |
  | `side` | string | none | `left` or `right`. | Two values |
  | `v` | array ref | none | The element. | Finite doubles |

- **Result:** The text `yes`, `no` or `unknown`; the first two are never wrong.
- **Errors:** `InvalidInput` for a wrong length, side or a nonfinite value.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $s = Signature()->standard(5);
  my @v = (0) x 32;
  @v[ 1, 10 ] = ( 1.0, 1.0 );
  print is_zero_divisor_float_in( $s, 'left', \@v ), "\n";
  ```

  ```text
  yes
  ```

- **Method:** Pivoted elimination with a rank cutoff; the gap must exceed 1024 times the cutoff for a sure answer. Derived; read: none.

### `annihilator_float_in`

- **In plain words:** Gives an orthonormal basis of the kernel of one-sided multiplication, in any dimension up to 64.
- **Call:** `annihilator_float_in($sig, $side, $v, \@out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | Signature object | none | The algebra. | `dim` up to 64 |
  | `side` | string | none | `left` or `right`. | Two values |
  | `v` | array ref | none | The element. | Finite doubles |
  | `out` | array ref | none | Room for the kernel vectors. | At least the kernel dimension |

- **Result:** The dimension of the kernel; orthonormal vectors are written into `out`.
- **Errors:** `InvalidInput` for a wrong length, side or a short `out`; `NoValue` for a degenerate basis.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $s = Signature()->standard(5);
  my @v = (0) x 32;
  @v[ 1, 10 ] = ( 1.0, 1.0 );
  my @out = (0) x 32;
  print annihilator_float_in( $s, 'left', \@v, \@out ), "\n";
  ```

  ```text
  8
  ```

- **Method:** The kernel from pivoted elimination, then two-pass Gram-Schmidt. Derived; read: none.

### `zero_divisor_from_octonions`

- **In plain words:** Builds a sedenion zero divisor from two orthonormal imaginary octonions.
- **Call:** `zero_divisor_from_octonions($a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref | none | Imaginary octonion, 7 numbers. | Unit length |
  | `b` | array ref | none | Imaginary octonion, 7 numbers. | Unit length, normal to a |

- **Result:** An array ref of 16 numbers: entries 1 to 7 are a, entries 9 to 15 are b.
- **Errors:** `InvalidInput` for a wrong length or vectors not orthonormal within 1024 epsilon.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my $z = zero_divisor_from_octonions( [ 1, (0) x 6 ], [ 0, 1, (0) x 5 ] );
  print "$z->[1] $z->[10]\n";
  ```

  ```text
  1 1
  ```

- **Method:** N = 2 and |a|^2 |b|^2 - (a.b)^2 = 1 give D2 = 0. Derived; read: none.

### `annihilator_angles`

- **In plain words:** Gives the four principal angles between the annihilators of two sedenion zero divisors.
- **Call:** `annihilator_angles($v, $u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | array ref | none | Sedenion zero divisor. | 16 numbers |
  | `u` | array ref | none | Sedenion zero divisor. | 16 numbers |

- **Result:** An array ref of 4 angles in radians, smallest first, in [0, pi/2].
- **Errors:** `InvalidInput` for a wrong length or an input that is not a zero divisor; `NoValue` when the test cannot decide.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect is_automorphism automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds two_term_zero_divisor_count two_term_zero_divisor_planes zero_divisor_work_len is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in zero_divisor_from_octonions annihilator_angles);

  my @v = (0.0) x 16;
  @v[ 1, 10 ] = ( 1.0, 1.0 );
  my $a = annihilator_angles( \@v, \@v );
  print $a->[0] < 1e-12 ? "zero\n" : "not zero\n";
  ```

  ```text
  zero
  ```

- **Method:** Singular values of A B^T by one-sided Jacobi, with sines from the residual. Derived; read: none.

### `large_work_len`

- **In plain words:** Gives the work length of the fast product for `n` parts.
- **Call:** `large_work_len($n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | Number of parts. | 2 to 4096 |

- **Result:** The integer work length; 0 when `n` is not a power of 2 from 2 to 4096.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(large_work_len);

  print large_work_len(16), "\n";
  ```

  ```text
  96
  ```

### `mul_large`

- **In plain words:** Multiplies two elements of a Cayley-Dickson algebra with 2 to 4096 parts.
- **Call:** `mul_large($gammas, $a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |
  | `a` | array ref | none | First element, N numbers. | N = 2 to the number of gammas |
  | `b` | array ref | none | Second element, N numbers. | same N |

- **Result:** An array ref of N numbers.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(mul_large);

  print "@{  mul_large([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]) }\n";
  ```

  ```text
  -60 12 30 24
  ```

### `mul_large_fast`

- **In plain words:** Multiplies with the fast product (about N log N work).
- **Call:** `mul_large_fast($gammas, $a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |
  | `a` | array ref | none | First element, N numbers. | N = 2 to the number of gammas |
  | `b` | array ref | none | Second element, N numbers. | same N |

- **Result:** An array ref of N numbers.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(mul_large_fast);

  print "@{  mul_large_fast([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]) }\n";
  ```

  ```text
  -60 12 30 24
  ```

### `mul_large_direct`

- **In plain words:** Multiplies with the direct sum over N squared terms.
- **Call:** `mul_large_direct($gammas, $a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |
  | `a` | array ref | none | First element, N numbers. | N = 2 to the number of gammas |
  | `b` | array ref | none | Second element, N numbers. | same N |

- **Result:** An array ref of N numbers.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(mul_large_direct);

  print "@{  mul_large_direct([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]) }\n";
  ```

  ```text
  -60 12 30 24
  ```

### `conj_large`

- **In plain words:** Gives the conjugate: the real part stays, the other parts change sign.
- **Call:** `conj_large($gammas, $a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |
  | `a` | array ref | none | First element, N numbers. | N = 2 to the number of gammas |

- **Result:** An array ref of N numbers.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(conj_large);

  print "@{  conj_large([-1, -1], [1, 2, 3, 4]) }\n";
  ```

  ```text
  1 -2 -3 -4
  ```

### `norm_large`

- **In plain words:** Gives the squared norm: the sum of the squares of the parts.
- **Call:** `norm_large($gammas, $a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |
  | `a` | array ref | none | First element, N numbers. | N = 2 to the number of gammas |

- **Result:** A number.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(norm_large);

  print norm_large([-1, -1], [1, 2, 3, 4]), "\n";
  ```

  ```text
  30
  ```

### `large_fast_multiplication_count`

- **In plain words:** Counts the real multiplications of the fast product.
- **Call:** `large_fast_multiplication_count($gammas)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |

- **Result:** An integer.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(large_fast_multiplication_count);

  print large_fast_multiplication_count([-1, -1, -1]), "\n";
  ```

  ```text
  58
  ```

### `large_multiplication_count`

- **In plain words:** Counts the real multiplications that `mul_large` uses.
- **Call:** `large_multiplication_count($gammas)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gammas` | array ref | none | The signs -1 or 1 of each doubling. | 1 to 12 values |

- **Result:** An integer.
- **Errors:** Bad gammas or a wrong length (`InvalidInput`); a nonfinite input (`InvalidInput`); overflow (`NoValue`).
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::Algebras qw(large_multiplication_count);

  print large_multiplication_count([-1, -1]), "\n";
  ```

  ```text
  16
  ```

## Errors

A call throws an object that derives from `Math::RiceMath::Algebras::Error`. There are two kinds:

- `Math::RiceMath::Algebras::Error::InvalidInput`: an argument is wrong. The cause can be a wrong length, a NaN or infinity, an output that is too short or an unknown type. The field `name` names the argument.
- `Math::RiceMath::Algebras::Error::NoValue`: the result does not exist. The cause can be an overflow, a step that gives no finite number or a value outside the domain of the function.

Both kinds have the methods `kind`, `message` and `throw`. They also turn into text when you print them. Catch an error with `eval`. Copy `$@` at once, then test it with `ref` and `isa`:

```perl
use strict;
use warnings;
use Math::RiceMath::Algebras qw(Signature inverse);

my $q  = Signature()->QUATERNION;
my @out = (0) x 4;
my $ok = eval { inverse( $q, [ 0, 0, 0, 0 ], \@out ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Algebras::Error::NoValue') ) {
        print 'no value: ', $error->message, "\n";
    }
    else {
        die $error;
    }
}
```

Pass on errors that you do not expect. Some rules to know:

- An element with zero norm has no inverse.
- The principal logarithm excludes zero and negative reals. A hyperbolic vector needs a real part larger than its size. A null vector needs a positive real part. `powf` has the same domain.
- A dual function checks its domain even when the slope is zero.
- A checked step can overflow where a different order of steps would not.

## Number types

Each numeric function takes an optional last argument, a scalar object from `scalar_type`.

- `scalar_type('f64')` is the default. It gives double precision.
- `scalar_type('f32')` rounds after each step to single precision. Give coefficients that are already converted, for example `$t->from_f64($value)`.
- `scalar_type('i64')` gives checked exact whole-number arithmetic for products, conjugates, norms, matrices, cross products, null-basis conversion and split-quaternion classification. It throws `NoValue` on overflow. Inverses, quotients, elementary functions and conversions that use halves need a float type.
- `basis_product`, the dual functions and `two_term_zero_divisors` take no type argument. The dual functions use native Perl floating arithmetic.

A scalar object has `kind`, `zero`, `one`, `from_f64`, `to_f64`, `from_sign`, `is_finite`, `is_valid`, `checked_add`, `checked_sub`, `checked_mul` and `checked_neg`. The checked methods give a value or `undef`.

## Accuracy

The Rust library is compared with exact and high-precision reference values. The report covers all 55 functions, with 1,453 exact rows, 1,244 single-precision rows and 1,255 double-precision rows. The largest errors found are 1.279 (single precision) and 1.898 (double precision), in units of `epsilon * scale`. These are measurements, not proofs for all inputs.

The Perl module uses the same formulas and the same coefficient order as the Rust library. It has its own tests, which check the examples on this page and results that are known exactly. A separate error measurement for Perl does not exist.

## Release notes

- Perl, version 0.1.2: install it with `cpanm Math::RiceMath::Algebras`. The module is on CPAN. It has the algebra functions, checked scalar arithmetic, signature constructors and typed errors. The source is also in this repository.

The full list of changes for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

### Additional checked operations

| Function | Call and result |
| --- | --- |
| `ratio_inverse` | `ratio_inverse($ratio)`: Returns a new exact reciprocal without changing the input. A zero ratio throws `NoValue`. |
| `rotation_from_matrix` | `rotation_from_matrix(\@matrix)`: Returns a unit quaternion from nine row-major matrix entries. Rejects nonfinite entries, nonorthogonal rows and determinants other than one. |
| `from_euler` | `from_euler(\@angles, $order)`: Returns a unit quaternion for three finite angles in radians about fixed axes. `order` is one of xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz, ignoring case. |
| `to_euler` | `to_euler(\@q, $order)`: Returns `(\@angles, $gimbal_lock)`. Uses the same fixed-axis orders as `from_euler`. At lock the third angle is zero. Rejects zero or nonfinite quaternions. |
| `to_axis_angle` | `to_axis_angle(\@q)`: Returns `(\@axis, $angle)` with a unit axis and a shortest angle in radians. Identity uses axis (1,0,0) and angle zero. Rejects zero or nonfinite quaternions. |
| `to_rotation_vector` | `to_rotation_vector(\@q)`: Returns the unit axis times the shortest angle in radians. Rejects zero or nonfinite quaternions. |
| `mean_rotation` | `mean_rotation(\@quaternions, \@weights)`: Returns the largest eigenvector of the weighted quaternion outer-product matrix. Inputs are a nonempty array of quaternion arrays and one finite nonnegative weight per quaternion with positive sum. Weights are scaled before accumulation. Quaternion signs do not matter. Tied largest eigenvalues give a deterministic result. |


## Technical notes

### Why a pure-Perl port

No compiler, Rust library, C library or foreign-function interface is needed. The runtime needs core Perl modules only. The port uses the same Cayley-Dickson signatures and coefficient order as the [Rust guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/index.md). The [C interface](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) and the [Python interface](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python.md) call the Rust implementation instead.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` for each Perl source and `podchecker` for modules with POD.
2. Check exception syntax, then `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. Compare each source with `perltidy --profile=perl/.perltidyrc -st` output.
4. `prove -I perl/lib -r perl/t` for all tests, including documentation and dist checks.

Lint exceptions use `## no critic (Policy::Name) -- reason` with a specific policy
and a reason. No new runtime dependency is needed for any example.
`20-docs.t` checks that the script and its output match this document and that
every exported name has an API table row. It reports the differing output line.
`21-dist.t` copies `perl/` to a temporary directory outside the checkout, verifies
manifest coverage, then runs `perl Makefile.PL`, `make distcheck`, and `make dist`.
It checks that a nonempty tarball exists, cleans up the temporary copy, and skips
with a reason when `make` is missing. It leaves no build products in the checkout.


`20-docs.t` also runs every example on this page. It takes each `perl` block that has a `text` block after it, runs the program with `perl -Iperl/lib` and compares its output with the `text` block.

### Full example

The following is the complete `perl/examples/example.pl`:

```perl
package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);

use Math::RiceMath::Algebras qw(Signature mul inverse dual_sin split_polar is_commutative);

my $quaternion = Signature()->QUATERNION;
my @i          = ( 0, 1, 0, 0 );
my @j          = ( 0, 0, 1, 0 );
my @product    = (0) x 4;
mul( $quaternion, \@i, \@j, \@product );
say 'i * j = [', join( q{, }, @product ), ']';

my @inverse = (0) x 4;
inverse( $quaternion, [ 2, 0, 0, 0 ], \@inverse );
say 'inverse of 2 = [', join( q{, }, @inverse ), ']';

my $dual = dual_sin( [ 0, 1 ] );
say 'dual sin(0 + e) = [', join( q{, }, @{$dual} ), ']';

my $polar = split_polar( [ 5, 3 ] );
say 'split polar = [', join( q{, }, map { sprintf '%.6f', $_ } @{$polar} ), ']';

say 'quaternions commutative: ', is_commutative($quaternion) ? 'yes' : 'no';

my @none = (0) x 4;
my $ok   = eval { inverse( $quaternion, [ 0, 0, 0, 0 ], \@none ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Algebras::Error::NoValue') ) {
        say 'caught ', $error->kind, ': ', $error->message;
    }
    else {
        croak "Unexpected error: $error";
    }
}
else {
    croak 'Expected the zero inverse to fail';
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
i * j = [0, 0, 0, 1]
inverse of 2 = [0.5, 0, 0, 0]
dual sin(0 + e) = [0, 1]
split polar = [4.000000, 0.693147]
quaternions commutative: no
caught NoValue: no value: the element is 0
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
