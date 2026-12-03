package Math::RiceMath::Algebras::Scalar;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);
use Math::BigInt;
use POSIX ();

use Math::RiceMath::Algebras::Error qw(invalid fit);

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(scalar_type);

my $I64_MIN = Math::BigInt->new('-9223372036854775808');
my $I64_MAX = Math::BigInt->new('9223372036854775807');
my $PI      = 4 * atan2 1, 1;

my %CONSTANT = (
    i64 => { mantissa_digits => 63 },
    f32 => {
        half => 0.5, two => 2.0, epsilon => 2**-23, mantissa_digits => 24,
        max  => ( 2 - 2**-23 ) * 2**127, min_positive => 2**-126,
        pi   => unpack( 'f', pack 'f', $PI ),
    },
    f64 => {
        half => 0.5, two => 2.0, epsilon => 2**-52, mantissa_digits => 53,
        max  => 1.7976931348623157e308, min_positive => 2.2250738585072014e-308,
        pi   => $PI,
    },
);

# The elementary functions of the trait Float (the libm functions of the Rust crate).
my %ELEMENTARY = (
    abs    => sub { return abs $_[0] },
    sqrt   => sub { return sqrt $_[0] },
    hypot  => sub { return POSIX::hypot( $_[0], $_[1] ) },
    exp    => sub { return exp $_[0] },
    exp_m1 => sub { return POSIX::expm1( $_[0] ) },
    ln     => sub { return log $_[0] },
    ln_1p  => sub { return POSIX::log1p( $_[0] ) },
    powf   => sub { return $_[0]**$_[1] },
    sin    => sub { return sin $_[0] },
    cos    => sub { return cos $_[0] },
    tan    => sub { return POSIX::tan( $_[0] ) },
    sinh   => sub { return POSIX::sinh( $_[0] ) },
    cosh   => sub { return POSIX::cosh( $_[0] ) },
    tanh   => sub { return POSIX::tanh( $_[0] ) },
    atan   => sub { return atan2 $_[0], 1 },
    atan2  => sub { return atan2 $_[0], $_[1] },
    atanh  => sub { return POSIX::atanh( $_[0] ) },
    scale2 => sub { return POSIX::ldexp( $_[0], $_[1] ) },
);

my %BIG = (
    add => sub { return $_[0]->copy->badd( $_[1] ) },
    sub => sub { return $_[0]->copy->bsub( $_[1] ) },
    mul => sub { return $_[0]->copy->bmul( $_[1] ) },
);
my %FLOAT = (
    add => sub { return $_[0] + $_[1] },
    sub => sub { return $_[0] - $_[1] },
    mul => sub { return $_[0] * $_[1] },
);

sub scalar_type { return __PACKAGE__->new( kind => $_[0] ) }

sub new {
    my ( $class, %fields ) = @_;
    my $kind = $fields{kind};
    invalid( 'kind', 'the kind must be i64, f32 or f64' )->throw if !defined $kind || !$CONSTANT{$kind};
    my $int = $kind eq 'i64';
    return bless { kind => $kind, zero => $int ? 0 : 0.0, one => $int ? 1 : 1.0 }, $class;
}

sub kind { return $_[0]->{kind} }
sub zero { return $_[0]->{zero} }
sub one  { return $_[0]->{one} }

sub constant {
    my ( $self, $name ) = @_;
    return $CONSTANT{ $self->{kind} }{$name} // invalid( 'name', 'there is no such constant for this kind' )->throw;
}

# The value rounded to the kind (f32: the nearest binary32 value).
sub from_f64 { return $_[0]->{kind} eq 'f32' ? unpack( 'f', pack 'f', $_[1] ) : 0.0 + $_[1] }
sub to_f64   { return 0.0 + $_[1] }
sub is_finite { return ( $_[1] - $_[1] ) == 0 ? 1 : 0 }
sub is_valid  { return $_[0]->{kind} eq 'i64' ? 1 : $_[0]->is_finite( $_[1] ) }
sub from_sign { return $_[0]->{kind} eq 'i64' ? $_[1] : 0.0 + $_[1] }

# The integer result as a Perl integer, or undef when it does not fit i64.
sub _int_result { return ( $_[0] < $I64_MIN || $_[0] > $I64_MAX ) ? undef : 0 + $_[0]->bstr }

sub _checked {
    my ( $self, $op, $left, $right ) = @_;
    if ( $self->{kind} eq 'i64' ) {
        return _int_result( $BIG{$op}->( Math::BigInt->new("$left"), Math::BigInt->new("$right") ) );
    }
    my $r = $self->from_f64( $FLOAT{$op}->( $left, $right ) );
    return $self->is_finite($r) ? $r : undef;
}

sub checked_add { return $_[0]->_checked( 'add', $_[1], $_[2] ) }
sub checked_sub { return $_[0]->_checked( 'sub', $_[1], $_[2] ) }
sub checked_mul { return $_[0]->_checked( 'mul', $_[1], $_[2] ) }

sub checked_neg {
    my ( $self, $v ) = @_;
    return $self->{kind} eq 'i64' ? _int_result( Math::BigInt->new("$v")->bneg ) : -$v;
}

# A result or an overflow error (NoValue) as in the Rust functions.
sub add  { return fit( $_[0]->checked_add( $_[1], $_[2] ) ) }
sub sub_ { return fit( $_[0]->checked_sub( $_[1], $_[2] ) ) }
sub mul  { return fit( $_[0]->checked_mul( $_[1], $_[2] ) ) }

# The binary exponent e of a finite nonzero value: 2^e <= |v| < 2^(e+1).
sub exponent {
    my ( undef, $e ) = POSIX::frexp( $_[1] );
    return $e - 1;
}

sub elementary {
    my ( $self, $name, @args ) = @_;
    my $code = $ELEMENTARY{$name} // invalid( 'name', 'there is no such elementary function' )->throw;
    return $self->from_f64( $code->(@args) );
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Scalar - the coefficient types i64, f32 and f64

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Scalar qw(scalar_type);
    scalar_type('i64')->checked_add( 9_223_372_036_854_775_807, 1 );    # undef

=head1 DESCRIPTION

The port of the Rust traits C<Scalar> and C<Float>. An object has a C<kind>
(C<i64>, C<f32> or C<f64>), C<zero> and C<one>. A checked operation gives the
value, or C<undef> when an C<i64> result does not fit or a float result is not
finite. C<add>, C<sub_> and C<mul> throw C<NoValue> instead. C<Math::BigInt>
does the C<i64> overflow test, so the digits equal the Rust value.

=head1 FUNCTIONS

=head2 scalar_type( $kind ), new( kind => $kind )

Make the object; another kind throws C<InvalidInput>.

=head2 kind, zero, one, constant( $name )

The fields, and C<half>, C<two>, C<epsilon>, C<mantissa_digits>, C<max>,
C<min_positive> or C<pi>.

=head2 from_f64, to_f64, from_sign, is_finite, is_valid

Conversions and tests of a value.

=head2 checked_add, checked_sub, checked_mul, checked_neg, add, sub_, mul

The checked operations, and the forms that throw.

=head2 exponent( $v ), elementary( $name, @args )

The binary exponent, and a function of the trait C<Float> (C<abs>, C<sqrt>,
C<hypot>, C<exp>, C<exp_m1>, C<ln>, C<ln_1p>, C<powf>, C<sin>, C<cos>, C<tan>,
C<sinh>, C<cosh>, C<tanh>, C<atan>, C<atan2>, C<atanh>, C<scale2>) rounded to
the kind.

=cut
