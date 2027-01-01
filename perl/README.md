# Math::RiceMath::Algebras

This pure Perl library calculates products, norms and inverses in Cayley-Dickson algebras.
It supports complex numbers, quaternions, octonions, split algebras and dual numbers.
It needs Perl 5.20 or later.
It has no runtime dependency outside Perl core.
Tests need `Test2::V0`.

Install release 0.1.2 from CPAN:

```sh
cpanm Math::RiceMath::Algebras
```

Multiply two quaternion units:

```perl
use strict;
use warnings;
use Math::RiceMath::Algebras qw(Signature mul);

my @product = (0) x 4;
mul( Signature()->QUATERNION, [0, 1, 0, 0], [0, 0, 1, 0], \@product );
print "i * j = [@product]\n";
```

The result is `i * j = [0 0 0 1]`.
See the [Perl guide](https://github.com/ricemath/ricemath-algebras/blob/HEAD/docs/perl.md).

To test an unpacked release, run `perl Makefile.PL`.
Then run `make test`.

License: MIT OR Apache-2.0.
See LICENSE for both licenses and the notices.

## C-header coverage

The Perl names below provide the corresponding C-header operations.
All angles are in radians; quaternions use `(w,x,y,z)` and matrices are row-major.

| C-header function | Perl name |
| --- | --- |
| `big_ratio_normalize` | `Math::RiceMath::Algebras::big_ratio` |
| `cd_conj` | `Math::RiceMath::Algebras::conj` |
| `cd_mul` | `Math::RiceMath::Algebras::mul` |
| `cd_norm` | `Math::RiceMath::Algebras::norm` |
| `check_expression` | `Math::RiceMath::Algebras::Expression::expression_check` |
| `division_associator` | `Math::RiceMath::Algebras::associator` |
| `division_commutator` | `Math::RiceMath::Algebras::commutator` |
| `division_div_left` | `Math::RiceMath::Algebras::div_left` |
| `division_div_right` | `Math::RiceMath::Algebras::div_right` |
| `division_inverse` | `Math::RiceMath::Algebras::inverse` |
| `division_moufang_left` | `Math::RiceMath::Algebras::moufang_left` |
| `division_moufang_middle` | `Math::RiceMath::Algebras::moufang_middle` |
| `division_moufang_right` | `Math::RiceMath::Algebras::moufang_right` |
| `interval_inverse` | `Math::RiceMath::Algebras::Interval::inverse_interval` |
| `interval_mul` | `Math::RiceMath::Algebras::Interval::mul_interval` |
| `interval_norm` | `Math::RiceMath::Algebras::Interval::norm_interval` |
| `ratio_new` | `Math::RiceMath::Algebras::ratio` |
| `bracketing_length` | `Math::RiceMath::Algebras::Expression::bracketing_length($n)` |
| `ratio_inverse` | `ratio_inverse($ratio)` |
| `rotation_from_matrix` | `rotation_from_matrix(\@matrix)` |
| `to_axis_angle` | `to_axis_angle(\@q)` returns `(\@axis, $angle)` |
| `to_rotation_vector` | `to_rotation_vector(\@q)` |
| `from_euler` | `from_euler(\@angles, $order)` |
| `to_euler` | `to_euler(\@q, $order)` returns `(\@angles, $gimbal_lock)` |
| `mean_rotation` | `mean_rotation(\@quaternions, \@weights)` |

Euler orders are case-insensitive strings: `xyz`, `xzy`, `yxz`, `yzx`, `zxy`, `zyx`,
`xyx`, `xzx`, `yxy`, `yzy`, `zxz`, `zyz`. Rotations apply about fixed axes in letter order.
At gimbal lock the last angle is zero. The mean uses the largest eigenvector of the weighted
quaternion outer-product matrix; weights must be nonnegative with a positive sum.
A repeated largest eigenvalue returns a deterministic eigenvector.
`ratio_inverse` returns a new exact rational and rejects zero with `NoValue`.
`bracketing_length` returns the checked unsigned 64-bit step count `2*n-1` and rejects zero.
