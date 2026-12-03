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
    return Math::RiceMath::Algebras::Error::InvalidInput->new( name => $_[0], reason => $_[1] );
}

sub no_value { return Math::RiceMath::Algebras::Error::NoValue->new( reason => $_[0] ) }

sub fit {
    my ($value) = @_;
    return $value if defined $value;
    return no_value('the result or an intermediate value does not fit the scalar type')->throw;
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Error - the error classes of every function

=head1 DESCRIPTION

The base class has C<kind>, C<message> and C<reason>; an object stringifies to
the text of the Rust C<Display>. The subclasses C<InvalidInput> (also C<name>)
and C<NoValue> are the Rust variants.

=head1 FUNCTIONS

=head2 throw

Throws the object, or makes one from the fields and throws it.

=head2 invalid( $name, $reason ), no_value( $reason )

Return an C<InvalidInput> or a C<NoValue> error.

=head2 fit( $value )

Returns C<$value>, or throws C<NoValue> when it is undefined (an overflow).

=cut
