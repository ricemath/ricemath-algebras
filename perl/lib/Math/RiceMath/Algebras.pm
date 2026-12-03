package Math::RiceMath::Algebras;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::Algebras::Error  qw(invalid no_value overflow fit);
use Math::RiceMath::Algebras::Scalar qw(scalar_type);

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(invalid no_value overflow fit scalar_type);

1;

__END__

=head1 NAME

Math::RiceMath::Algebras - Pure-Perl Cayley-Dickson algebras

=head1 SYNOPSIS

    use Math::RiceMath::Algebras ();

=head1 DESCRIPTION

This distribution provides the foundation for a pure-Perl port of
ricemath-algebras. It requires no compiler and no runtime dependencies outside
the Perl core. It exports on request C<invalid>, C<no_value>, C<overflow> and
C<fit> (see L<Math::RiceMath::Algebras::Error>) and C<scalar_type> (see
L<Math::RiceMath::Algebras::Scalar>).

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
