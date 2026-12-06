package Math::RiceMath::Algebras::Error;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);
use overload
    q{""}    => sub { return $_[0]->message },
    fallback => 1;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(invalid no_value fit);

sub new { my ( $class, %fields ) = @_; return bless {%fields}, $class }

sub throw {
    my ( $class, %fields ) = @_;
    my $error = ref $class ? $class : $class->new(%fields);
    die $error;    ## no critic (ErrorHandling::RequireCarping) -- throws an error object
}

sub kind    { return 'Error' }
sub message { my ($self) = @_; return $self->kind }

sub invalid {
    my ( $name, $reason ) = @_;
    return Math::RiceMath::Algebras::Error::InvalidInput->new( name => $name, reason => $reason );
}

sub no_value {
    my ($reason) = @_;
    return Math::RiceMath::Algebras::Error::NoValue->new( reason => $reason );
}

sub fit {
    my ($value) = @_;
    return $value if defined $value;
    return no_value('the result or an intermediate value does not fit the scalar type')->throw;
}

## no critic (Modules::ProhibitMultiplePackages) -- one file holds the error classes
package Math::RiceMath::Algebras::Error::InvalidInput;

use parent -norequire, 'Math::RiceMath::Algebras::Error';

sub kind    { return 'InvalidInput' }
sub name    { my ($self) = @_; return $self->{name} }
sub message { my ($self) = @_; return "invalid input $self->{name}: $self->{reason}" }

## no critic (Modules::ProhibitMultiplePackages) -- one file holds the error classes
package Math::RiceMath::Algebras::Error::NoValue;

use parent -norequire, 'Math::RiceMath::Algebras::Error';

sub kind    { return 'NoValue' }
sub message { my ($self) = @_; return "no value: $self->{reason}" }

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Error - the error classes of every function

=head1 DESCRIPTION

An error object stringifies to the text of the Rust C<Display>. The subclasses
C<InvalidInput> and C<NoValue> are the Rust variants.

=head1 FUNCTIONS

=head2 throw, invalid, no_value, fit

Throw an object; make an C<InvalidInput> or C<NoValue>; throw C<NoValue> for an
undefined (overflow) value.

=cut
