package Math::RiceMath::Algebras::Error;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);
use overload
    q{""}    => sub { return $_[0]->message },
    fallback => 1;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(invalid no_value overflow fit);

sub new {
    my ( $class, %fields ) = @_;
    return bless {%fields}, $class;
}

sub throw {
    my ( $class, %fields ) = @_;
    my $error = ref $class ? $class : $class->new(%fields);
    die $error;    ## no critic (ErrorHandling::RequireCarping) -- throws an error object
}

sub kind    { return 'Error' }
sub message { return $_[0]->kind }
sub reason  { return $_[0]->{reason} }

## no critic (Modules::ProhibitMultiplePackages) -- one file holds the error classes
package Math::RiceMath::Algebras::Error::InvalidInput;

our @ISA = ('Math::RiceMath::Algebras::Error');

sub kind    { return 'InvalidInput' }
sub name    { return $_[0]->{name} }
sub message { return "invalid input $_[0]->{name}: $_[0]->{reason}" }

## no critic (Modules::ProhibitMultiplePackages) -- one file holds the error classes
package Math::RiceMath::Algebras::Error::NoValue;

our @ISA = ('Math::RiceMath::Algebras::Error');

sub kind    { return 'NoValue' }
sub message { return "no value: $_[0]->{reason}" }

## no critic (Modules::ProhibitMultiplePackages) -- back to the main package for the helpers
package Math::RiceMath::Algebras::Error;

sub invalid {
    my ( $name, $reason ) = @_;
    return Math::RiceMath::Algebras::Error::InvalidInput->new( name => $name, reason => $reason );
}

sub no_value {
    my ($reason) = @_;
    return Math::RiceMath::Algebras::Error::NoValue->new( reason => $reason );
}

sub overflow {
    return no_value('the result or an intermediate value does not fit the scalar type');
}

sub fit {
    my ($value) = @_;
    return defined $value ? $value : overflow()->throw;
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Error - the error classes of every function

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Error qw(invalid no_value);
    invalid( 'x', 'a coefficient is NaN or infinite' )->throw;

=head1 DESCRIPTION

The base class has the methods C<kind>, C<message> and C<reason>. The message is
the text of the Rust C<Display> of C<Error>. There is one subclass for each Rust
variant: C<Math::RiceMath::Algebras::Error::InvalidInput> (also C<name>) and
C<Math::RiceMath::Algebras::Error::NoValue>. An error object stringifies to its
message.

=head1 FUNCTIONS

=head2 throw

Throws the object, or makes one from the fields and throws it.

=head2 invalid( $name, $reason )

Returns an C<InvalidInput> error for the argument C<$name>.

=head2 no_value( $reason )

Returns a C<NoValue> error.

=head2 overflow

Returns the C<NoValue> error of a value that does not fit the scalar type.

=head2 fit( $value )

Returns C<$value>, or throws C<overflow> when it is undefined.

=cut
