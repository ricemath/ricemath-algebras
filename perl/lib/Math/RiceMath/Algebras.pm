package Math::RiceMath::Algebras;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::Algebras::Error  qw(invalid no_value fit);
use Math::RiceMath::Algebras::Scalar qw(scalar_type);

use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        qw(basis_product mul conj norm);
use Math::RiceMath::Algebras::Division  qw(inverse div_right div_left commutator associator
    moufang_left moufang_right moufang_middle);
use Math::RiceMath::Algebras::Dual qw(dual_sin dual_cos dual_tan dual_sinh dual_cosh dual_tanh
    dual_atan dual_sqrt dual_powf dual_asin dual_acos dual_asinh dual_acosh dual_atanh dual_exp_m1
    dual_ln_1p);
use Math::RiceMath::Algebras::ExpLog qw(exp ln powf sin cos sinh cosh);
use Math::RiceMath::Algebras::Matrix qw(left_mul_matrix right_mul_matrix cross7
    two_term_zero_divisors is_zero_divisor_pair);
use Math::RiceMath::Algebras::Properties qw(is_commutative is_associative is_alternative
    is_flexible is_composition);
use Math::RiceMath::Algebras::SplitComplex qw(split_polar split_from_polar to_null_basis
    from_null_basis split_sqrt split_sin split_cos);
use Math::RiceMath::Algebras::SplitQuaternion qw(split_quaternion_to_matrix
    split_quaternion_from_matrix split_quaternion_kind);
sub Signature { return 'Math::RiceMath::Algebras::Signature' }

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(invalid no_value fit scalar_type Signature basis_product mul conj norm
    inverse div_right div_left commutator associator moufang_left moufang_right moufang_middle dual_sin dual_cos dual_tan dual_sinh dual_cosh dual_tanh
    dual_atan dual_sqrt dual_powf dual_asin dual_acos dual_asinh dual_acosh dual_atanh dual_exp_m1
    dual_ln_1p exp ln powf sin cos sinh cosh left_mul_matrix right_mul_matrix cross7
    two_term_zero_divisors is_zero_divisor_pair is_commutative is_associative is_alternative
    is_flexible is_composition split_polar split_from_polar to_null_basis from_null_basis
    split_sqrt split_sin split_cos split_quaternion_to_matrix split_quaternion_from_matrix
    split_quaternion_kind);

1;

__END__

=head1 NAME

Math::RiceMath::Algebras - Pure-Perl Cayley-Dickson algebras

=head1 SYNOPSIS

    use Math::RiceMath::Algebras ();

=head1 DESCRIPTION

This distribution provides the foundation for a pure-Perl port of
ricemath-algebras. It requires no compiler and no runtime dependencies outside
the Perl core. It exports on request C<invalid>, C<no_value> and
C<fit> (see L<Math::RiceMath::Algebras::Error>) and C<scalar_type> (see
L<Math::RiceMath::Algebras::Scalar>).

C<Signature> returns the signature class name for C<Signature-E<gt>new(\@gammas)>;
see L<Math::RiceMath::Algebras::Signature>. C<basis_product>, C<mul>, C<conj>
and C<norm> are exported on request; see L<Math::RiceMath::Algebras::Cd>
for their arguments, coefficient types and error rules.

C<inverse>, C<div_right>, C<div_left>, C<commutator>, C<associator>,
C<moufang_left>, C<moufang_right> and C<moufang_middle> are exported on request;
see L<Math::RiceMath::Algebras::Division> for arguments, formulas and errors.

C<dual_sin>, C<dual_cos>, C<dual_tan>, C<dual_sinh>, C<dual_cosh>, C<dual_tanh>,
C<dual_atan>, C<dual_sqrt>, C<dual_powf>, C<dual_asin>, C<dual_acos>, C<dual_asinh>,
C<dual_acosh>, C<dual_atanh>, C<dual_exp_m1> and C<dual_ln_1p> are exported on request;
see L<Math::RiceMath::Algebras::Dual>.

Element functions C<exp>, C<ln>, C<powf>, C<sin>, C<cos>, C<sinh>, C<cosh>:
see L<Math::RiceMath::Algebras::ExpLog>. C<left_mul_matrix>, C<right_mul_matrix>,
C<cross7>, C<two_term_zero_divisors>, C<is_zero_divisor_pair>:
see L<Math::RiceMath::Algebras::Matrix>.

C<is_commutative>, C<is_associative>, C<is_alternative>, C<is_flexible> and
C<is_composition>: see L<Math::RiceMath::Algebras::Properties>. C<split_polar>,
C<split_from_polar>, C<to_null_basis>, C<from_null_basis>, C<split_sqrt>,
C<split_sin> and C<split_cos>: see L<Math::RiceMath::Algebras::SplitComplex>.
C<split_quaternion_to_matrix>, C<split_quaternion_from_matrix> and
C<split_quaternion_kind>: see L<Math::RiceMath::Algebras::SplitQuaternion>.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
