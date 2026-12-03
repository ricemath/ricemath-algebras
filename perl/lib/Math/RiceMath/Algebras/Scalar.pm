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
    abs  => sub { return abs $_[0] },
    sqrt => sub { return sqrt $_[0] },
    exp  => sub { return exp $_[0] },
    ln   => sub { return log $_[0] },
    sin  => sub { return sin $_[0] },
    cos  => sub { return cos $_[0] },
    atan => sub { return atan2 $_[0], 1 },
    atan2 => sub { return atan2 $_[0], $_[1] },
    powf  => sub { return $_[0]**$_[1] },
    ( map { my $f = POSIX->can($_); ( $_ => sub { return $f->(@_) } ) } qw(hypot tan sinh cosh tanh atanh) ),
    exp_m1 => sub { return POSIX::expm1( $_[0] ) },
    ln_1p  => sub { return POSIX::log1p( $_[0] ) },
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
sub from_f64  { return $_[0]->{kind} eq 'f32' ? unpack( 'f', pack 'f', $_[1] ) : 0.0 + $_[1] }
sub to_f64    { return 0.0 + $_[1] }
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

=head1 DESCRIPTION

The port of the Rust traits C<Scalar> and C<Float> for the kinds C<i64>, C<f32>
and C<f64>. A checked operation gives the value, or C<undef> on overflow;
C<add>, C<sub_> and C<mul> throw C<NoValue> instead.

=head1 FUNCTIONS

=head2 scalar_type, new, kind, zero, one, constant

Make the object (another kind throws C<InvalidInput>) and read its fields.

=head2 from_f64, to_f64, from_sign, is_finite, is_valid, exponent, elementary

Conversions, tests and the elementary functions of the trait C<Float>.

=head2 checked_add, checked_sub, checked_mul, checked_neg, add, sub_, mul

The checked operations, and the forms that throw.

=cut
