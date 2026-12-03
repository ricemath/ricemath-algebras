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
        half            => 0.5,
        two             => 2.0,
        epsilon         => 2**-23,
        mantissa_digits => 24,
        max             => ( 2 - 2**-23 ) * 2**127,
        min_positive    => 2**-126,
        pi              => unpack( 'f', pack 'f', $PI ),
    },
    f64 => {
        half            => 0.5,
        two             => 2.0,
        epsilon         => 2**-52,
        mantissa_digits => 53,
        max             => 1.7976931348623157e308,
        min_positive    => 2.2250738585072014e-308,
        pi              => $PI,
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

sub scalar_type {
    my ($kind) = @_;
    return Math::RiceMath::Algebras::Scalar->new( kind => $kind );
}

sub new {
    my ( $class, %fields ) = @_;
    my $kind = $fields{kind};
    if ( !defined $kind || !exists $CONSTANT{$kind} ) {
        invalid( 'kind', 'the kind must be i64, f32 or f64' )->throw;
    }
    my $is_int = $kind eq 'i64';
    return bless { kind => $kind, zero => $is_int ? 0 : 0.0, one => $is_int ? 1 : 1.0 }, $class;
}

sub kind { return $_[0]->{kind} }
sub zero { return $_[0]->{zero} }
sub one  { return $_[0]->{one} }

sub constant {
    my ( $self, $name ) = @_;
    my $value = $CONSTANT{ $self->{kind} }{$name};
    if ( !defined $value ) {
        invalid( 'name', 'there is no such constant for this kind' )->throw;
    }
    return $value;
}

# The value rounded to the kind (f32: the nearest binary32 value).
sub from_f64 {
    my ( $self, $v ) = @_;
    return $self->{kind} eq 'f32' ? unpack( 'f', pack 'f', $v ) : 0.0 + $v;
}

sub to_f64 { return 0.0 + $_[1] }

sub is_finite {
    my ( $self, $v ) = @_;
    return ( $v - $v ) == 0 ? 1 : 0;
}

sub is_valid {
    my ( $self, $v ) = @_;
    return $self->{kind} eq 'i64' ? 1 : $self->is_finite($v);
}

sub from_sign {
    my ( $self, $v ) = @_;
    return $self->{kind} eq 'i64' ? $v : 0.0 + $v;
}

# The integer result as a Perl integer, or undef when it does not fit i64.
sub _int_result {
    my ($big) = @_;
    return ( $big < $I64_MIN || $big > $I64_MAX ) ? undef : 0 + $big->bstr;
}

# The float result rounded to the kind, or undef when it is not finite.
sub _float_result {
    my ( $self, $v ) = @_;
    my $r = $self->from_f64($v);
    return $self->is_finite($r) ? $r : undef;
}

sub _checked {
    my ( $self, $op, $left, $right ) = @_;
    if ( $self->{kind} eq 'i64' ) {
        my ( $x, $y ) = ( Math::BigInt->new("$left"), Math::BigInt->new("$right") );
        my %big = (
            add => sub { return $x->copy->badd($y) },
            sub => sub { return $x->copy->bsub($y) },
            mul => sub { return $x->copy->bmul($y) },
        );
        return _int_result( $big{$op}->() );
    }
    my %float = (
        add => sub { return $left + $right },
        sub => sub { return $left - $right },
        mul => sub { return $left * $right },
    );
    return $self->_float_result( $float{$op}->() );
}

sub checked_add { return $_[0]->_checked( 'add', $_[1], $_[2] ) }
sub checked_sub { return $_[0]->_checked( 'sub', $_[1], $_[2] ) }
sub checked_mul { return $_[0]->_checked( 'mul', $_[1], $_[2] ) }

sub checked_neg {
    my ( $self, $v ) = @_;
    return $self->{kind} eq 'i64' ? _int_result( Math::BigInt->new("$v")->bneg ) : -$v;
}

# A result or an overflow error (NoValue) as in the Rust functions.
sub add { return fit( $_[0]->checked_add( $_[1], $_[2] ) ) }
sub sub_ { return fit( $_[0]->checked_sub( $_[1], $_[2] ) ) }
sub mul { return fit( $_[0]->checked_mul( $_[1], $_[2] ) ) }

# The binary exponent e of a finite nonzero value: 2^e <= |v| < 2^(e+1).
sub exponent {
    my ( $self, $v ) = @_;
    my ( undef, $e ) = POSIX::frexp($v);
    return $e - 1;
}

sub elementary {
    my ( $self, $name, @args ) = @_;
    my $code = $ELEMENTARY{$name};
    if ( !defined $code ) {
        invalid( 'name', 'there is no such elementary function' )->throw;
    }
    return $self->from_f64( $code->(@args) );
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Scalar - the coefficient types i64, f32 and f64

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Scalar qw(scalar_type);
    my $s = scalar_type('i64');
    $s->checked_add( 9_223_372_036_854_775_807, 1 );    # undef: does not fit

=head1 DESCRIPTION

The port of the Rust traits C<Scalar> and C<Float>. An object has a C<kind>
(C<i64>, C<f32> or C<f64>), C<zero> and C<one>. A checked operation gives the
value, or C<undef> when an C<i64> result does not fit or a float result is not
finite. C<add>, C<sub_> and C<mul> throw a C<NoValue> error instead. An C<i64>
result is a Perl integer with the digits of the Rust value (C<Math::BigInt> does
the overflow test).

=head1 FUNCTIONS

=head2 scalar_type( $kind )

Returns the scalar object of the kind.

=head2 new( kind => $kind )

Makes a scalar object. Another kind throws C<InvalidInput>.

=head2 kind, zero, one

The fields of the object.

=head2 constant( $name )

One of C<half>, C<two>, C<epsilon>, C<mantissa_digits>, C<max>,
C<min_positive> and C<pi>.

=head2 from_f64( $v ), to_f64( $v )

The value nearest to C<$v> in the kind, and the value as a double.

=head2 is_finite( $v ), is_valid( $v )

True for a finite value; every C<i64> is valid.

=head2 from_sign( $v )

The value of C<$v> in the kind.

=head2 checked_add, checked_sub, checked_mul, checked_neg

The checked operations.

=head2 add, sub_, mul

The checked operations that throw C<NoValue> on overflow.

=head2 exponent( $v )

The binary exponent of a finite nonzero value.

=head2 elementary( $name, @args )

An elementary function of the trait C<Float>: C<abs>, C<sqrt>, C<hypot>,
C<exp>, C<exp_m1>, C<ln>, C<ln_1p>, C<powf>, C<sin>, C<cos>, C<tan>, C<sinh>,
C<cosh>, C<tanh>, C<atan>, C<atan2>, C<atanh> and C<scale2>. The result is
rounded to the kind.

=cut
