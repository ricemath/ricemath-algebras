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
sub Signature { return 'Math::RiceMath::Algebras::Signature' }

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(invalid no_value fit scalar_type Signature basis_product mul conj norm
    inverse div_right div_left commutator associator moufang_left moufang_right moufang_middle);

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

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
