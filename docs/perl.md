# Math::RiceMath::Algebras, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with numbers that have more than one part. A complex number has two
parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time
and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist
uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual
numbers to get the exact slope of a formula. The library gives you the product, the inverse, the
exponential and more for all these numbers. For example, you can multiply two turns and get one turn
that does both.

This is a pure-Perl library. It needs no compiler, Rust library or C library.
Runtime dependencies are Perl core modules only.

## Install

Use Perl 5.20 or later. The library uses core Perl modules and has no native build step.
Use a platform with Perl and its core POSIX module. The arithmetic assumes IEEE binary32 and
binary64 floats.
No separate platform certification is claimed.
Version 0.1.1 is in this repository. It is not on CPAN.

From a checkout, run this command at the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For a local installation, change to `perl/` and run:

```sh
perl Makefile.PL
make
make test
make install
```

Tests need `Test2::V0`. Run the tests from this checkout so that the page and reference data are
available.
Use this import line: `use Math::RiceMath::Algebras ();`.
No names are exported by default. You can import selected names with
`use Math::RiceMath::Algebras qw(Signature mul);`.

## Quick start

This complete program multiplies quaternion parts, inverts a number,
and catches a zero inverse. It is also `perl/examples/example.pl`.
Run each program with `perl -Iperl/lib program.pl` from the repository root.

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

This complete program catches a wrong-length input.

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
my $ok = eval { Math::RiceMath::Algebras::mul($sig, [1, 2], [1, 0, 0, 0], \@out); 1 };
if (!$ok) {
    my $error = $@;
    if (ref($error) && $error->isa('Math::RiceMath::Algebras::Error::InvalidInput')) {
        say $error->kind, ': ', $error->name;
        say $error->{reason};
    } else {
        die $error;
    }
}
```

```text
InvalidInput: a
the length must be the dimension of the signature
```

## Functions

- **Element**: one number of an algebra. It is a list of parts, such as the 4 parts of a quaternion.
- **Algebra**: a set of elements with a way to add and multiply them.
- **Signature**: a short list of -1, 0 and 1 that picks the algebra. It has up to 6 values.
- **Doubling**: one step that makes an algebra twice as big. Six doublings give 64 parts.
- **Cayley-Dickson construction**: the rule that makes each new algebra from the one before.
- **Complex number**: a number with 2 parts. The second part squared is -1.
- **Quaternion**: a number with 4 parts. It describes turns in 3D space. The order of a product
matters.
- **Octonion**: a number with 8 parts. The grouping of a product matters.
- **Sedenion**: a number with 16 parts.
- **Split-complex number**: a number with 2 parts. The second part squared is +1.
- **Split quaternion**: a number with 4 parts. It is the same as a 2 by 2 real matrix.
- **Dual number**: a number `[value, slope]`. The second part squared is 0. It gives exact slopes.
- **Conjugate**: the same element with the sign of every part changed except the real part.
- **Norm**: the squared size of an element.
- **Commutative**: the order of a product does not matter.
- **Associative**: the grouping of a product does not matter.
- **Rapidity**: the size of a boost. It has no unit and is not an ordinary angle.
- **Finite**: a number that is neither NaN nor infinity.
- **Derivative**: the rate at which a function changes when its input changes.
- **Vector part**: all coefficients after the real coefficient.
- **Null vector**: a vector part whose quadratic norm is zero.
- **Hyperbolic vector**: a vector part whose quadratic norm is negative.
- **Moufang identity**: a rule for regrouping products with one repeated element.
- **`InvalidInput`**: the error for a wrong input, such as a wrong length or NaN.
- **`NoValue`**: the error when no finite answer exists.

A coefficient is one part of an element. An array reference is a Perl value such as `[1, 2]`.
The real coefficient comes first. A matrix uses row order: finish one row before the next.
All general algebra coefficients have no unit. Angles use radians. Rapidity has no unit.
Each call below includes its module name.

| Function | Arguments (optional final t for numeric calls) | Result |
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

### `Signature`

**In plain words:** Gets the class that selects an algebra. Use its constructors to choose the number of parts and their multiplication rules.

**Call:** `Math::RiceMath::Algebras::Signature()`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No arguments | Use constructors after this call |

**Result:** The class name `Math::RiceMath::Algebras::Signature`, as a string. It has no unit. Use
`->QUATERNION` or `->new(\@gammas)` on this class to make a signature object.

**Errors:** None for this call. The constructor methods of Signature can throw `InvalidInput`;
correct the level count or gamma list.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say $sig->dim;
```

```text
4
```

**Method:** Returns the signature class name.

### `scalar_type`

**In plain words:** Selects checked integer arithmetic or floating-point arithmetic.

**Call:** `Math::RiceMath::Algebras::scalar_type($kind)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| kind | string | none | Arithmetic type | i64, f32 or f64 |

**Result:** A `Math::RiceMath::Algebras::Scalar` object. Its kind is i64, f32 or f64.
Its zero and one fields hold the additive and multiplicative identities for that type.
Read them with `->zero` and `->one`. These fields have no unit.

**Errors:** `InvalidInput` names `kind` for an unknown type. Use i64, f32 or f64.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $type = Math::RiceMath::Algebras::scalar_type('f32');
say $type->kind;
```

```text
f32
```

**Method:** Selects the arithmetic rules for the named type.

### `invalid`

**In plain words:** Makes an error object for a bad argument. It does not throw the error.

**Call:** `Math::RiceMath::Algebras::invalid($name, $reason)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| name | string | none | Bad argument name | Use the caller argument name |
| reason | string | none | Why the input is wrong | Use a clear message |

**Result:** A `Math::RiceMath::Algebras::Error::InvalidInput` object. It stores name (the argument
name) and reason (the cause). Its kind is InvalidInput. Its message describes the error. It has no
unit. Call `->throw` to throw it.

**Errors:** None. Call `->throw` on the returned object to throw it.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $error = Math::RiceMath::Algebras::invalid('a', 'use four parts');
say $error->message;
```

```text
invalid input a: use four parts
```

**Method:** Stores the argument name and reason in an InvalidInput object.

### `no_value`

**In plain words:** Makes an error object for a calculation with no value. It does not throw the error.

**Call:** `Math::RiceMath::Algebras::no_value($reason)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| reason | string | none | Why the calculation fails | Use a clear message |

**Result:** A `Math::RiceMath::Algebras::Error::NoValue` object. It stores reason (the cause). Its
kind is NoValue. Its message describes the error. It has no unit. Call `->throw` to throw it.

**Errors:** None. Call `->throw` on the returned object to throw it.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $error = Math::RiceMath::Algebras::no_value('the norm is zero');
say $error->message;
```

```text
no value: the norm is zero
```

**Method:** Stores the reason in a NoValue object.

### `fit`

**In plain words:** Returns a value when it is defined. Throws an error when the value is missing.

**Call:** `Math::RiceMath::Algebras::fit($value)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | scalar or undef | same as value | Value to check | undef throws NoValue |

**Result:** The input scalar, with the same type and unit. An undef input throws NoValue.

**Errors:** `NoValue` for undef. Supply a defined result, or catch the failed checked operation.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

say Math::RiceMath::Algebras::fit(42);
```

```text
42
```

**Method:** Tests whether the value is defined.

### `basis_product`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Call:** `Math::RiceMath::Algebras::basis_product($sig, $i, $j)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| i | integer | none | Basis index | 0 to sig->dim - 1 |
| j | integer | none | Basis index | 0 to sig->dim - 1 |

**Result:** An array reference `[sign, index]`. Sign is -1, 0 or 1. Index identifies the resulting
basis part. Both are integers with no unit.

**Errors:** `InvalidInput` names i or j for an invalid index. Use an integer from 0 to sig->dim - 1.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my $result = Math::RiceMath::Algebras::basis_product($sig, 1, 2);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1, 3]
```

**Method:** Follows the doubling rule block by block.

### `mul`

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Call:** `Math::RiceMath::Algebras::mul($sig, $a, $b, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| b | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes `a b`. It returns no value. It writes numbers with no unit to out. Extra slots
stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::mul($sig, [0, 1, 0, 0], [0, 0, 1, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 0, 1]
```

**Method:** Applies the Cayley-Dickson doubling rule level by level.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `conj`

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Call:** `Math::RiceMath::Algebras::conj($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes conjugate `a*`. It returns no value. It writes numbers with no unit to out. Extra
slots stay intact.

**Errors:** `InvalidInput`: correct the array length, nonfinite coefficients or output capacity.
`NoValue`: the smallest i64 cannot be negated; change the input or use a float type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::conj($sig, [1, 2, 3, 4], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1, -2, -3, -4]
```

**Method:** Negates every part except the first.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `norm`

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Call:** `Math::RiceMath::Algebras::norm($sig, $a, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** A numeric scalar with no unit: the weighted sum of coefficient squares. It can be zero
or negative. It is not a square root.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say Math::RiceMath::Algebras::norm($sig, [1, 2, 3, 4]);
```

```text
30
```

**Method:** Adds each part squared, weighted by the signature.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `inverse`

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Call:** `Math::RiceMath::Algebras::inverse($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients; nonzero norm |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes `a*/N(a)`; requires nonzero norm. It returns no value. It writes numbers with no
unit to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type. A zero element or a zero norm gives `NoValue`; choose an invertible
denominator.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::inverse($sig, [2, 0, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.5, 0, 0, 0]
```

**Method:** Divides the conjugate by the norm.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `div_right`

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Call:** `Math::RiceMath::Algebras::div_right($sig, $a, $b, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| b | array reference | none | Element, real part first | Exactly sig->dim finite coefficients; nonzero norm |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes `a inverse(b)`. It returns no value. It writes numbers with no unit to out. Extra
slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type. A zero element or a zero norm gives `NoValue`; choose an invertible
denominator.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::div_right($sig, [1, 2, 0, 0], [2, 0, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.5, 1, 0, 0]
```

**Method:** Multiplies `a` by the inverse of `b`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `div_left`

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Call:** `Math::RiceMath::Algebras::div_left($sig, $a, $b, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| b | array reference | none | Element, real part first | Exactly sig->dim finite coefficients; nonzero norm |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes `inverse(b) a`. It returns no value. It writes numbers with no unit to out. Extra
slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type. A zero element or a zero norm gives `NoValue`; choose an invertible
denominator.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::div_left($sig, [1, 2, 0, 0], [2, 0, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.5, 1, 0, 0]
```

**Method:** Multiplies the inverse of `b` by `a`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `commutator`

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Call:** `Math::RiceMath::Algebras::commutator($sig, $a, $b, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| b | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes `a b - b a`. It returns no value. It writes numbers with no unit to out. Extra
slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::commutator($sig, [0, 1, 0, 0], [0, 0, 1, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 0, 2]
```

**Method:** Computes both products and subtracts.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `associator`

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Call:** `Math::RiceMath::Algebras::associator($sig, $a, $b, $c, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| b | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| c | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes `(a b) c - a (b c)`. It returns no value. It writes numbers with no unit to out.
Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::associator($sig, [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 0, 0]
```

**Method:** Computes both groupings and subtracts.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `moufang_left`

**In plain words:** Measures the difference between the two sides of the left Moufang identity. A zero result means that this identity holds for these inputs.

**Call:** `Math::RiceMath::Algebras::moufang_left($sig, $x, $y, $z, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| x | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| y | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| z | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes `z (x (z y)) - ((z x) z) y`. It returns no value. It writes numbers with no unit
to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::moufang_left($sig, [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 0, 0]
```

**Method:** Subtracts ((z x) z) y from z (x (z y)).

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `moufang_right`

**In plain words:** Measures the difference between the two sides of the right Moufang identity. A zero result means that this identity holds for these inputs.

**Call:** `Math::RiceMath::Algebras::moufang_right($sig, $x, $y, $z, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| x | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| y | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| z | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes `x (z (y z)) - ((x z) y) z`. It returns no value. It writes numbers with no unit
to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::moufang_right($sig, [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 0, 0]
```

**Method:** Subtracts ((x z) y) z from x (z (y z)).

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `moufang_middle`

**In plain words:** Measures the difference between the two sides of the middle Moufang identity. A zero result means that this identity holds for these inputs.

**Call:** `Math::RiceMath::Algebras::moufang_middle($sig, $x, $y, $z, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| x | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| y | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| z | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes `(z x) (y z) - (z (x y)) z`. It returns no value. It writes numbers with no unit
to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::moufang_middle($sig, [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 0, 0]
```

**Method:** Subtracts (z (x y)) z from (z x) (y z).

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `exp`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Call:** `Math::RiceMath::Algebras::exp($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes element exponential. It returns no value. It writes numbers with no unit to out.
Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::exp($sig, [1, 0.5, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[2.38552, 1.30321, 0, 0]
```

**Method:** Splits the element into its real and other parts and uses the series of each part.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `ln`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Call:** `Math::RiceMath::Algebras::ln($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients; in the logarithm domain (see Errors) |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes principal logarithm in its real domain. It returns no value. It writes numbers
with no unit to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type. `NoValue`: zero and negative reals have no principal logarithm here. For a
hyperbolic vector, the real part must exceed its magnitude. For a null vector, the real part must be
positive. Choose an element in this domain, even for powf with p = 0.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::ln($sig, [1, 0.5, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.111572, 0.463648, 0, 0]
```

**Method:** Splits the element into its real and other parts and uses the log of the size and the
angle.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `powf`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Call:** `Math::RiceMath::Algebras::powf($sig, $a, $p, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients; in the logarithm domain (see Errors) |
| p | number | none | Real exponent | Finite |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes `exp(p ln(a))`, with logarithm domain even at `p=0`. It returns no value. It
writes numbers with no unit to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type. `NoValue`: zero and negative reals have no principal logarithm here. For a
hyperbolic vector, the real part must exceed its magnitude. For a null vector, the real part must be
positive. Choose an element in this domain, even for powf with p = 0. `InvalidInput`: use a finite
exponent p.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::powf($sig, [4, 0, 0, 0], 0.5, \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[2, 0, 0, 0]
```

**Method:** Computes `exp(p * ln(a))`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `sin`

**In plain words:** Gives the sine of an element.

**Call:** `Math::RiceMath::Algebras::sin($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | radians | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes element sine. It returns no value. It writes numbers with no unit to out. Extra
slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::sin($sig, [1, 0.5, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.948865, 0.281549, 0, 0]
```

**Method:** Splits the real and vector parts and applies the sine addition formula.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `cos`

**In plain words:** Gives the cosine of an element.

**Call:** `Math::RiceMath::Algebras::cos($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | radians | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes element cosine. It returns no value. It writes numbers with no unit to out. Extra
slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::cos($sig, [1, 0.5, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.609259, -0.438487, 0, 0]
```

**Method:** Splits the real and vector parts and applies the cosine addition formula.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `sinh`

**In plain words:** Gives the hyperbolic sine of an element.

**Call:** `Math::RiceMath::Algebras::sinh($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes element hyperbolic sine. It returns no value. It writes numbers with no unit to
out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::sinh($sig, [1, 0.5, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1.03134, 0.739792, 0, 0]
```

**Method:** Splits the real and vector parts and applies the hyperbolic sine addition formula.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `cosh`

**In plain words:** Gives the hyperbolic cosine of an element.

**Call:** `Math::RiceMath::Algebras::cosh($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** Writes element hyperbolic cosine. It returns no value. It writes numbers with no unit to
out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 4;
Math::RiceMath::Algebras::cosh($sig, [1, 0.5, 0, 0], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1.35418, 0.563421, 0, 0]
```

**Method:** Splits the real and vector parts and applies the hyperbolic cosine addition formula.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `dual_sin`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Call:** `Math::RiceMath::Algebras::dual_sin($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | radians for value; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[sin(a), b cos(a)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_sin([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.479426, 0.877583]
```

**Method:** Uses the rule that the slope of sine is cosine.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_cos`

**In plain words:** Gives the cosine of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_cos($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | radians for value; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[cos(a), -b sin(a)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_cos([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.877583, -0.479426]
```

**Method:** Uses the rule that the slope of cosine is minus sine.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_tan`

**In plain words:** Gives the tangent of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_tan($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | radians for value; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[tan(a), b (1+tan(a)^2)]`;
excludes poles.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type. Avoid
tangent poles and values so close to a pole that the slope overflows.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_tan([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.546302, 1.29845]
```

**Method:** Uses the rule that the slope of tangent is one plus tangent squared.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_sinh`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_sinh($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[sinh(a), b cosh(a)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_sinh([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.521095, 1.12763]
```

**Method:** Uses the rule that the slope of sinh is cosh.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_cosh`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_cosh($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[cosh(a), b sinh(a)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_cosh([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1.12763, 0.521095]
```

**Method:** Uses the rule that the slope of cosh is sinh.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_tanh`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_tanh($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[tanh(a), b sech(a)^2]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_tanh([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.462117, 0.786448]
```

**Method:** Uses the rule that the slope of tanh is one minus tanh squared.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_atan`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Call:** `Math::RiceMath::Algebras::dual_atan($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (radians). Slope is
the derivative times the input slope, per input unit. The formula is `[atan(a), b/(1+a^2)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_atan([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.463648, 0.8]
```

**Method:** Uses the rule that the slope of arctangent is one over one plus the square.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_sqrt`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Call:** `Math::RiceMath::Algebras::dual_sqrt($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; x->[0] > 0 |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[sqrt(a), b/(2 sqrt(a))]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`NoValue`: require `x->[0] > 0`, even when the slope is zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_sqrt([4, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[2, 0.25]
```

**Method:** Uses the rule that the slope of the square root is one over twice the root.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_powf`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Call:** `Math::RiceMath::Algebras::dual_powf($x, $p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; x->[0] > 0 |
| p | number | none | Real exponent | Finite |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[a^p, b p a^(p-1)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`InvalidInput`: use a finite exponent p. `NoValue`: require `x->[0] > 0`, even when the slope is
zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_powf([2, 1], 3);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[8, 12]
```

**Method:** Uses the power rule for the slope.

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_asin`

**In plain words:** Gives the angle whose sine is the number, and its slope.

**Call:** `Math::RiceMath::Algebras::dual_asin($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; abs(x->[0]) < 1 |

**Result:** A new array reference `[value, slope]`. Value is the function result (radians). Slope is
the derivative times the input slope, per input unit. The formula is `[asin(a), b/sqrt(1-a^2)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`NoValue`: require `abs(x->[0]) < 1`, even when the slope is zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_asin([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.523599, 1.1547]
```

**Method:** Uses [asin(a), b * (1/sqrt(1-a*a))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_acos`

**In plain words:** Gives the angle whose cosine is the number, and its slope.

**Call:** `Math::RiceMath::Algebras::dual_acos($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; abs(x->[0]) < 1 |

**Result:** A new array reference `[value, slope]`. Value is the function result (radians). Slope is
the derivative times the input slope, per input unit. The formula is `[acos(a), -b/sqrt(1-a^2)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`NoValue`: require `abs(x->[0]) < 1`, even when the slope is zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_acos([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1.0472, -1.1547]
```

**Method:** Uses [acos(a), b * (-1/sqrt(1-a*a))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_asinh`

**In plain words:** Gives the inverse hyperbolic sine of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_asinh($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[asinh(a), b/sqrt(1+a^2)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_asinh([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.481212, 0.894427]
```

**Method:** Uses [asinh(a), b * (1/sqrt(1+a*a))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_acosh`

**In plain words:** Gives the inverse hyperbolic cosine of a number greater than one and its slope.

**Call:** `Math::RiceMath::Algebras::dual_acosh($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; x->[0] > 1 |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[acosh(a), b/sqrt(a^2-1)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`NoValue`: require `x->[0] > 1`, even when the slope is zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_acosh([2, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1.31696, 0.57735]
```

**Method:** Uses [acosh(a), b * (1/sqrt(a*a-1))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_atanh`

**In plain words:** Gives the inverse hyperbolic tangent of a number and its slope.

**Call:** `Math::RiceMath::Algebras::dual_atanh($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; abs(x->[0]) < 1 |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[atanh(a), b/(1-a^2)]`.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`NoValue`: require `abs(x->[0]) < 1`, even when the slope is zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_atanh([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.549306, 1.33333]
```

**Method:** Uses [atanh(a), b * (1/(1-a*a))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_exp_m1`

**In plain words:** Gives the exponential minus one and its slope. It keeps accuracy near zero.

**Call:** `Math::RiceMath::Algebras::dual_exp_m1($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; any finite value |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[exp(a)-1, b exp(a)]`, stable
near zero.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_exp_m1([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.648721, 1.64872]
```

**Method:** Uses [exp(a)-1, b * (exp(a))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `dual_ln_1p`

**In plain words:** Gives the natural logarithm of one plus the number and its slope. It keeps accuracy near zero.

**Call:** `Math::RiceMath::Algebras::dual_ln_1p($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | array reference | none; slope per input unit | [value, slope] | Exactly two finite numbers; x->[0] > -1 |

**Result:** A new array reference `[value, slope]`. Value is the function result (no unit). Slope is
the derivative times the input slope, per input unit. The formula is `[ln(1+a), b/(1+a)]`, stable
near zero.

**Errors:** `InvalidInput`: supply an array reference with exactly two finite numbers. `NoValue`: a
checked step overflows or has no finite result; use smaller values or another number type.
`NoValue`: require `x->[0] > -1`, even when the slope is zero.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::dual_ln_1p([0.5, 1]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.405465, 0.666667]
```

**Method:** Uses [ln(1+a), b * (1/(1+a))] for [a,b].

This function uses native Perl floating arithmetic. It has no scalar-type argument or separate f32
mode.
### `left_mul_matrix`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Call:** `Math::RiceMath::Algebras::left_mul_matrix($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim squared slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes row-major matrix of `x -> a x`. It returns no value. It writes numbers with no
unit to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 16;
Math::RiceMath::Algebras::left_mul_matrix($sig, [1, 2, 3, 4], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1, -2, -3, -4, 2, 1, -4, 3, 3, 4, 1, -2, 4, -3, 2, 1]
```

**Method:** Fills each column with the product of `a` and one basic block.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `right_mul_matrix`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Call:** `Math::RiceMath::Algebras::right_mul_matrix($sig, $a, $out, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| out | array reference | none | Room for the result | At least sig->dim squared slots |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** Writes row-major matrix of `x -> x a`. It returns no value. It writes numbers with no
unit to out. Extra slots stay intact.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients, and
enough output slots. `NoValue`: a checked step overflows or has no finite result; use smaller values
or another number type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
my @out = (0) x 16;
Math::RiceMath::Algebras::right_mul_matrix($sig, [1, 2, 3, 4], \@out);
my $result = \@out;
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1, -2, -3, -4, 2, 1, 4, -3, 3, -4, 1, 2, 4, 3, -2, 1]
```

**Method:** Fills each column with the product of one basic block and `a`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `cross7`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Call:** `Math::RiceMath::Algebras::cross7($u, $v, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | array reference | none | Vector in e1 to e7 order | Exactly seven finite numbers |
| v | array reference | none | Vector in e1 to e7 order | Exactly seven finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** A new array reference with seven numbers. They are the imaginary octonion product in e1
to e7 order. They have no unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::cross7([1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0, 0, 1, 0, 0, 0, 0]
```

**Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `is_zero_divisor_pair`

**In plain words:** Tests whether two nonzero elements have a zero product in the stated order.

**Call:** `Math::RiceMath::Algebras::is_zero_divisor_pair($sig, $a, $b, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| a | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| b | array reference | none | Element, real part first | Exactly sig->dim finite coefficients |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** A Perl boolean, 1 or 0, with no unit. It is 1 only when both inputs are nonzero and a
times b is exactly zero. The order matters. This is an exact zero test, with no tolerance.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->SPLIT_COMPLEX;
say Math::RiceMath::Algebras::is_zero_divisor_pair($sig, [1, 1], [1, -1]);
```

```text
1
```

**Method:** Checks that both elements are nonzero, then tests their ordered product for exact zero.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `two_term_zero_divisors`

**In plain words:** Finds pairs of elements with two nonzero parts whose ordered product is zero.

**Call:** `Math::RiceMath::Algebras::two_term_zero_divisors($sig, $out)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |
| out | array reference | none | Room for pair records | Any capacity, including zero |

**Result:** An integer count with no unit. The function writes array records `[i,j,s,k,l,t]` into
the available out slots. Each record means `(e_i + s e_j)(e_k + t e_l) = 0`. Indices satisfy i < j
and k < l. Signs s and t are +1 or -1. The count includes records that do not fit in out. Unused
slots stay intact.

**Errors:** None for valid arguments of the stated types.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->SPLIT_COMPLEX;
my @pairs = (undef) x 1;
say Math::RiceMath::Algebras::two_term_zero_divisors($sig, \@pairs);
say join q{, }, @{$pairs[0]};
```

```text
2
0, 1, 1, 0, 1, -1
```

**Method:** Tests all ordered pairs of two-term elements with coefficients +1 or -1.

Records are ordered by i, j, s, k, l, then t. Signs are tried as +1, then -1.
A full search grows quickly with dimension. Start with a small signature.
### `is_commutative`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Call:** `Math::RiceMath::Algebras::is_commutative($sig)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |

**Result:** A Perl boolean, 1 or 0, with no unit. It is 1 when a times b equals b times a for all
elements.

**Errors:** None for valid arguments of the stated types.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say Math::RiceMath::Algebras::is_commutative($sig) ? 'yes' : 'no';
```

```text
no
```

**Method:** Checks every pair of basic blocks.

### `is_associative`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Call:** `Math::RiceMath::Algebras::is_associative($sig)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |

**Result:** A Perl boolean, 1 or 0, with no unit. It is 1 when (a times b) times c equals a times (b
times c) for all elements.

**Errors:** None for valid arguments of the stated types.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say Math::RiceMath::Algebras::is_associative($sig) ? 'yes' : 'no';
```

```text
yes
```

**Method:** Checks every triple of basic blocks.

### `is_alternative`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Call:** `Math::RiceMath::Algebras::is_alternative($sig)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |

**Result:** A Perl boolean, 1 or 0, with no unit. It is 1 when (a a) b = a (a b) and (b a) a = b (a
a) for all elements.

**Errors:** None for valid arguments of the stated types.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say Math::RiceMath::Algebras::is_alternative($sig) ? 'yes' : 'no';
```

```text
yes
```

**Method:** Checks the alternative law on the basic blocks.

### `is_flexible`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Call:** `Math::RiceMath::Algebras::is_flexible($sig)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |

**Result:** A Perl boolean, 1 or 0, with no unit. It is 1 when (a b) a = a (b a) for all elements.

**Errors:** None for valid arguments of the stated types.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say Math::RiceMath::Algebras::is_flexible($sig) ? 'yes' : 'no';
```

```text
yes
```

**Method:** Checks the flexible law on the basic blocks.

### `is_composition`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Call:** `Math::RiceMath::Algebras::is_composition($sig)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sig | Signature object | none | Selects the algebra | 0 to 6 levels; dimension 1 to 64 |

**Result:** A Perl boolean, 1 or 0, with no unit. It is 1 when N(a b) = N(a) N(b) for all elements.
N is the quadratic norm.

**Errors:** None for valid arguments of the stated types.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $sig = Math::RiceMath::Algebras::Signature()->QUATERNION;
say Math::RiceMath::Algebras::is_composition($sig) ? 'yes' : 'no';
```

```text
yes
```

**Method:** Checks the composition law on the basic blocks.

### `split_polar`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Call:** `Math::RiceMath::Algebras::split_polar($z, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| z | array reference | same unit for both parts | [real, split part] | Exactly two finite numbers; z->[0] > abs(z->[1]) |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference `[rho, phi]`. Rho is the radius, with the input unit. Phi is
rapidity (boost size), with no unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type. `NoValue`: require z->[0] > abs(z->[1]); use a point in the open right sector.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_polar([5, 3]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[4, 0.693147]
```

**Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent
of `z1 / z0`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_from_polar`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Call:** `Math::RiceMath::Algebras::split_from_polar($rho, $phi, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| rho | number | same as result | Radius | Finite and nonnegative |
| phi | number | none | Rapidity (boost size) | Finite |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference `[rho*cosh(phi), rho*sinh(phi)]`. Both parts have the same unit as
rho.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type. `InvalidInput`: use a nonnegative radius and a finite rapidity.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_from_polar(4, 0.5);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[4.5105, 2.08438]
```

**Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `to_null_basis`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Call:** `Math::RiceMath::Algebras::to_null_basis($z, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| z | array reference | same unit for both parts | [real, split part] | Exactly two finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** A new array reference `[a+b, a-b]` for input `[a,b]`. Both coordinates have the input
unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::to_null_basis([5, 3]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[8, 2]
```

**Method:** Adds and subtracts the two parts.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `from_null_basis`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Call:** `Math::RiceMath::Algebras::from_null_basis($p, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| p | array reference | same unit for both parts | [p0, p1] null coordinates | Exactly two finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference `[(p0+p1)/2, (p0-p1)/2]`. Both coordinates have the input unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::from_null_basis([8, 2]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[5, 3]
```

**Method:** Adds and subtracts the two parts, then halves them.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_sqrt`

**In plain words:** Gives the principal square root of a split-complex number in the closed right sector.

**Call:** `Math::RiceMath::Algebras::split_sqrt($z, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| z | array reference | none | [real, split part] | Exactly two finite numbers; z->[0] >= abs(z->[1]) |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference `[real, split part]`: the principal square root. Treat the input
and result as numbers with no unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type. `NoValue`: require z->[0] >= abs(z->[1]); use a point in the closed right sector.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_sqrt([5, 4]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[2, 1]
```

**Method:** Takes square roots of the two null coordinates and converts back.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_sin`

**In plain words:** Gives the sine of a split-complex number.

**Call:** `Math::RiceMath::Algebras::split_sin($z, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| z | array reference | radians | [real, split part] | Exactly two finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference `[real, split part]`: the split-complex sine. Both parts have no
unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_sin([0.5, 0.25]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.464521, 0.217117]
```

**Method:** Uses [sin(a) cos(b), cos(a) sin(b)] for [a,b].

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_cos`

**In plain words:** Gives the cosine of a split-complex number.

**Call:** `Math::RiceMath::Algebras::split_cos($z, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| z | array reference | radians | [real, split part] | Exactly two finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference `[real, split part]`: the split-complex cosine. Both parts have no
unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_cos([0.5, 0.25]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[0.850301, -0.118612]
```

**Method:** Uses [cos(a) cos(b), -sin(a) sin(b)] for [a,b].

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_quaternion_to_matrix`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Call:** `Math::RiceMath::Algebras::split_quaternion_to_matrix($q, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| q | array reference | none | [r, e, h, m] | Exactly four finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** A new array reference `[r+m, e+h, h-e, r-m]`. These four numbers form a 2 by 2 matrix in
row order. They have no unit.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_quaternion_to_matrix([1, 2, 3, 4]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[5, 5, 1, -3]
```

**Method:** Puts sums and differences of the four parts in the matrix cells.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_quaternion_from_matrix`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Call:** `Math::RiceMath::Algebras::split_quaternion_from_matrix($m, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | array reference | none | Matrix in row order | Exactly four finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | f32 or f64 |

**Result:** A new array reference with four split-quaternion parts `[r,e,h,m]`. They have no unit.
This conversion needs a float type.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

my $result = Math::RiceMath::Algebras::split_quaternion_from_matrix([5, 5, 1, -3]);
say '[', join(', ', map { sprintf '%.6g', $_ } @{$result}), ']';
```

```text
[1, 2, 3, 4]
```

**Method:** Adds and subtracts matrix cells and halves them.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

### `split_quaternion_kind`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Call:** `Math::RiceMath::Algebras::split_quaternion_kind($q, $t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| q | array reference | none | [r, e, h, m] | Exactly four finite numbers |
| t (optional) | Scalar object | none | Arithmetic; default f64 | i64, f32 or f64 |

**Result:** An integer with no unit. The vector norm sign gives 1 for elliptic, 0 for parabolic and
-1 for hyperbolic. A zero vector is parabolic. The real coefficient does not affect the result.

**Errors:** `InvalidInput`: use array references of the stated length, finite coefficients.
`NoValue`: a checked step overflows or has no finite result; use smaller values or another number
type.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Algebras ();

say Math::RiceMath::Algebras::split_quaternion_kind([0, 2, 1, 0]);
```

```text
1
```

**Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

For single precision, pass `Math::RiceMath::Algebras::scalar_type('f32')` as t.
Convert each input with `$t->from_f64($value)` first. Each checked step rounds to f32.

## Errors

Calls throw objects derived from `Math::RiceMath::Algebras::Error`:

- `Math::RiceMath::Algebras::Error::InvalidInput`: a bad argument, dimension,
  output capacity, or nonfinite input. `name` identifies the argument.
- `Math::RiceMath::Algebras::Error::NoValue`: arithmetic overflow, a nonfinite
  intermediate or result, or an operation outside its domain.

Both have `kind`, `message`, stringification, and `throw`. Catch with `eval`,
copy `$@` immediately, and test `ref($error)` and `->isa(...)` as in the example.
Propagate unexpected errors. A zero-norm inverse has no value. The principal
logarithm excludes zero and negative reals; a hyperbolic vector requires the real
part to exceed its magnitude, and a null vector requires a positive real part.
`powf` inherits this domain. Dual domain restrictions apply even when the
infinitesimal coefficient is zero. Checked intermediate overflow can reject a
computation whose mathematical result would fit after a rearrangement.

Both exception objects store a `reason` field, read as `$error->{reason}`.
InvalidInput also stores `name`, read with `->name`. NoValue has no name field.
Use `->kind` and `->message` to inspect either error. There is no `reason` accessor method.

## Number types

`out` is caller-owned and must already hold at least `dim` slots, or `dim*dim`
for a multiplication matrix. Functions that write `out` return no value;
extra slots stay intact. Do not rely on output contents after an exception.
Dual and split-number functions return new array references.

An optional final scalar object `t = scalar_type('f64')` selects arithmetic for
numeric functions except `basis_product`, the dual functions, the five algebra property
tests and `two_term_zero_divisors`. The default is `f64`. Use `scalar_type('f32')` for
rounding after each operation, or `scalar_type('i64')` for checked exact integer
products, conjugates, norms, identity differences, multiplication matrices, cross products,
to_null_basis, split_quaternion_kind and split_quaternion_to_matrix. Inverses,
quotients, elementary functions, and conversions involving halves need floats.
Supply coefficients already converted to the chosen type, for example with
`$t->from_f64($value)` for f32. Dual functions use native Perl floating arithmetic.

The i64 range is -9223372036854775808 to 9223372036854775807.
Floating-point numbers store a finite number of binary digits: 24 for f32 and 53 for f64.
NaN means not a number. NaN and infinity are not valid floating inputs.
Integer inputs must be integers in range; do not pass fractions to i64 arithmetic.

Signature constructors and accessors:

The signature class has `new(\@gammas)`, `standard($levels)`, `gammas`, `levels`,
`dim`, `gamma($index)`, and `weight($index)` methods. Each gamma is -1, 0, or 1;
`MAX_LEVELS` is 6 and `MAX_DIM` is 64. Named constructors are `REAL`, `COMPLEX`,
`QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`,
`SPLIT_QUATERNION`, and `SPLIT_OCTONION`.

Scalar methods:

Scalar objects expose `kind`, `zero`, `one`, `constant($name)`, conversions
`from_f64`, `to_f64`, `from_sign`, checks `is_finite`, `is_valid`, and
`checked_add`, `checked_sub`, `checked_mul`, `checked_neg` (value or `undef`).
Their `add`, `sub_`, and `mul` methods throw on overflow; `exponent` and
`elementary` supply the floating operations used by the port.

## Accuracy

The Perl tests compare integer results with exact rational reference results.
They compare floating results with high-precision reference values and independent checks.
They also test product identities, inverse identities and error cases.
The bounds account for number type, input size and cancellation.
Passing these checks does not promise a fixed number of correct decimal digits for every input.

A Perl replay of the two floating reference tables compared 5,969 f64 components.
It also compared 5,785 components from the f32 input table.
The largest scaled errors were below 1.898 for f64 and 1.176 for f32.
The largest f64 error was in the slope from dual_tanh. The largest f32-table error was in mul.
A scaled error is the absolute difference divided by the type epsilon and the row scale.
Epsilon is the spacing above 1: about 2.22e-16 for f64 and 1.19e-7 for f32.
These are measured results for the supplied reference cases, not bounds for all possible inputs.
Dual functions use native Perl floats even for inputs from the f32 table.
Perl uses native math functions for dual numbers, so last digits can differ.
See the [validation
report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json).

## Release notes

### Unreleased

- This page gives plain-language help for every Perl function.
- The checkout contains Math::RiceMath::Algebras version 0.1.1. There is no CPAN release.

The [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md) list
releases of the other packages.
Those registry releases do not install this Perl library.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).
Include the signature, number type, input and error message.

## Technical notes

Run `tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` for each Perl source and `podchecker` for modules with POD.
2. Check exception syntax, then `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. Compare each source with `perltidy --profile=perl/.perltidyrc -st` output.
4. `prove -I perl/lib -r perl/t` for all tests, including documentation and dist checks.

Lint exceptions use `## no critic (Policy::Name) -- reason` with a specific policy
and a reason. No new runtime dependency is needed for any example.
`20-docs.t` checks that the script and its output match this document and that
every exported name has a linked API table row and a complete function section. It reports the
differing output line. It also runs every Perl block in this page
and compares its complete output with the following text block.
`21-dist.t` copies `perl/` to a temporary directory outside the checkout, verifies
manifest coverage, then runs `perl Makefile.PL`, `make distcheck`, and `make dist`.
It checks that a nonempty tarball exists, cleans up the temporary copy, and skips
with a reason when `make` is missing. It leaves no build products in the checkout.

The port uses the same Cayley-Dickson signatures and coefficient order as the
[Rust guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/index.md).
The [C interface](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) and
[Python interface](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python.md) call Rust
instead.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
