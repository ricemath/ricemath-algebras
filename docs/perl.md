# Perl

## Status

`perl/` contains `Math::RiceMath::Algebras` version 0.1.0. It is not on CPAN.
Nothing is published. The distribution includes the algebra API, checked scalar
arithmetic, signature constructors, and typed errors.

## Why this route

This is a pure-Perl port: no compiler, Rust library, C library, or foreign-function
interface is needed. Runtime dependencies are Perl core modules only. The port
uses the same Cayley-Dickson signatures and coefficient order as the
[Rust guide](guide/index.md). The [C interface](c-api.md) and
[Python interface](python.md) instead call the Rust implementation.

## Setup

Use Perl 5.20 or later. From the repository root, run the example directly:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For a local installation, use the usual MakeMaker workflow from `perl/`:

```sh
perl Makefile.PL
make
make test
make install
```

Tests need `Test2::V0`; the library has no non-core runtime dependency.
The documentation test needs the repository's `docs/perl.md`, so run the test
suite from this checkout. `make distcheck` and `make dist` check the manifest and
build a local archive; they do not publish it.

## API

Import names explicitly with `use Math::RiceMath::Algebras qw(Signature mul);`.
No names are exported by default. In the table, `sig` is a signature object,
`a`, `b`, `c`, `x`, `y`, `z`, `u`, `v`, `m`, and `out` are array references,
and `p`, `rho`, and `phi` are real scalars unless stated otherwise.
Elements have exactly `sig->dim` coefficients, real coefficient first.
All coefficients are dimensionless; angles are in radians.

`out` is caller-owned and must already hold at least `dim` slots, or `dim*dim`
for a multiplication matrix. Functions that write `out` return no value;
extra slots stay intact. Do not rely on output contents after an exception.
Dual and split-number functions return new array references.

An optional final scalar object `t = scalar_type('f64')` selects arithmetic for
numeric functions except `basis_product`, the dual functions, and
`two_term_zero_divisors`. The default is `f64`. Use `scalar_type('f32')` for
rounding after each operation, or `scalar_type('i64')` for checked exact integer
products, conjugates, norms, defects, matrices, cross products, null-basis
conversion, and split-quaternion classification/matrix conversion. Inverses,
quotients, elementary functions, and conversions involving halves need floats.
Supply coefficients already converted to the chosen type, for example with
`$t->from_f64($value)` for f32. Dual functions use native Perl floating arithmetic.

| Function | Arguments (optional final `t` as above) | Result |
|---|---|---|
| `Signature` | none | Signature class name; use `Signature()->QUATERNION` or `Signature()->new(\@gammas)` |
| `scalar_type` | kind: `i64`, `f32`, or `f64` | Checked scalar object |
| `invalid` | argument name, reason strings | `Error::InvalidInput` object; does not throw until `->throw` |
| `no_value` | reason string | `Error::NoValue` object; does not throw until `->throw` |
| `fit` | scalar value or `undef` | Value, or throws `NoValue` for `undef` |
| `basis_product` | sig, i, j (basis indices) | `[sign, index]` for the basis product |
| `mul` | sig, a, b, out | Writes `a b` |
| `conj` | sig, a, out | Writes conjugate `a*` |
| `norm` | sig, a | Quadratic norm (may be zero or negative), not its square root |
| `inverse` | sig, a, out | Writes `a*/N(a)`; requires nonzero norm |
| `div_right` | sig, a, b, out | Writes `a inverse(b)` |
| `div_left` | sig, a, b, out | Writes `inverse(b) a` |
| `commutator` | sig, a, b, out | Writes `a b - b a` |
| `associator` | sig, a, b, c, out | Writes `(a b) c - a (b c)` |
| `moufang_left` | sig, x, y, z, out | Writes `z (x (z y)) - ((z x) z) y` |
| `moufang_right` | sig, x, y, z, out | Writes `x (z (y z)) - ((x z) y) z` |
| `moufang_middle` | sig, x, y, z, out | Writes `(z x) (y z) - (z (x y)) z` |
| `exp` | sig, a, out | Writes element exponential |
| `ln` | sig, a, out | Writes principal logarithm in its real domain |
| `powf` | sig, a, p, out | Writes `exp(p ln(a))`, with logarithm domain even at `p=0` |
| `sin` | sig, a, out | Writes element sine |
| `cos` | sig, a, out | Writes element cosine |
| `sinh` | sig, a, out | Writes element hyperbolic sine |
| `cosh` | sig, a, out | Writes element hyperbolic cosine |
| `dual_sin` | x = `[a,b]` | `[sin(a), b cos(a)]` |
| `dual_cos` | x = `[a,b]` | `[cos(a), -b sin(a)]` |
| `dual_tan` | x = `[a,b]` | `[tan(a), b (1+tan(a)^2)]`; excludes poles |
| `dual_sinh` | x = `[a,b]` | `[sinh(a), b cosh(a)]` |
| `dual_cosh` | x = `[a,b]` | `[cosh(a), b sinh(a)]` |
| `dual_tanh` | x = `[a,b]` | `[tanh(a), b sech(a)^2]` |
| `dual_atan` | x = `[a,b]` | `[atan(a), b/(1+a^2)]` |
| `dual_sqrt` | x = `[a,b]`, a > 0 | `[sqrt(a), b/(2 sqrt(a))]` |
| `dual_powf` | x = `[a,b]`, p; a > 0 | `[a^p, b p a^(p-1)]` |
| `dual_asin` | x = `[a,b]`, abs(a) < 1 | `[asin(a), b/sqrt(1-a^2)]` |
| `dual_acos` | x = `[a,b]`, abs(a) < 1 | `[acos(a), -b/sqrt(1-a^2)]` |
| `dual_asinh` | x = `[a,b]` | `[asinh(a), b/sqrt(1+a^2)]` |
| `dual_acosh` | x = `[a,b]`, a > 1 | `[acosh(a), b/sqrt(a^2-1)]` |
| `dual_atanh` | x = `[a,b]`, abs(a) < 1 | `[atanh(a), b/(1-a^2)]` |
| `dual_exp_m1` | x = `[a,b]` | `[exp(a)-1, b exp(a)]`, stable near zero |
| `dual_ln_1p` | x = `[a,b]`, a > -1 | `[ln(1+a), b/(1+a)]`, stable near zero |
| `left_mul_matrix` | sig, a, out | Writes row-major matrix of `x -> a x` |
| `right_mul_matrix` | sig, a, out | Writes row-major matrix of `x -> x a` |
| `cross7` | u, v (seven coefficients each) | Seven-component imaginary octonion product |
| `is_zero_divisor_pair` | sig, a, b | Boolean: both nonzero and ordered product exactly zero |
| `two_term_zero_divisors` | sig, out | Total count; writes `[i,j,s,k,l,t]` entries into available slots; truncated output still returns full count |
| `is_commutative` | sig | Boolean: all elements commute |
| `is_associative` | sig | Boolean: all elements associate |
| `is_alternative` | sig | Boolean: both alternative laws hold |
| `is_flexible` | sig | Boolean: flexible law holds |
| `is_composition` | sig | Boolean: norm is multiplicative |
| `split_polar` | z (two coefficients), z0 > abs(z1) | `[rho, phi]` in the right sector |
| `split_from_polar` | rho >= 0, phi | `[rho cosh(phi), rho sinh(phi)]` |
| `to_null_basis` | z = `[a,b]` | `[a+b, a-b]` |
| `from_null_basis` | p (two null coordinates) | Half-sum and half-difference |
| `split_sqrt` | z in the closed right sector | Principal split-complex square root |
| `split_sin` | z (two coefficients) | Split-complex sine |
| `split_cos` | z (two coefficients) | Split-complex cosine |
| `split_quaternion_to_matrix` | q = `[r,e,h,m]` (four coefficients) | Row-major `[r+m, e+h, h-e, r-m]` |
| `split_quaternion_from_matrix` | m (four row-major entries) | Four split-quaternion coefficients; float type required |
| `split_quaternion_kind` | q (four coefficients) | `1` elliptic, `0` parabolic, `-1` hyperbolic, from vector norm sign |

The signature class has `new(\@gammas)`, `standard($levels)`, `gammas`, `levels`,
`dim`, `gamma($index)`, and `weight($index)` methods. Each gamma is -1, 0, or 1;
`MAX_LEVELS` is 6 and `MAX_DIM` is 64. Named constructors are `REAL`, `COMPLEX`,
`QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`,
`SPLIT_QUATERNION`, and `SPLIT_OCTONION`.

Scalar objects expose `kind`, `zero`, `one`, `constant($name)`, conversions
`from_f64`, `to_f64`, `from_sign`, checks `is_finite`, `is_valid`, and
`checked_add`, `checked_sub`, `checked_mul`, `checked_neg` (value or `undef`).
Their `add`, `sub_`, and `mul` methods throw on overflow; `exponent` and
`elementary` supply the floating operations used by the port.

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

## Lint and tests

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

## Example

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
