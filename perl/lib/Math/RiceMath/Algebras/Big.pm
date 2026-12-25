package Math::RiceMath::Algebras::Big;
use 5.020;
use strict;
use warnings;
use Exporter                        qw(import);
use Math::BigInt                    ();
use Math::BigRat                    ();
use POSIX                           ();
use Math::RiceMath::Algebras::Error qw(invalid no_value);
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(big_ratio big_ratio_from_f64 big_ratio_to_f64 big_ratio_quotient);

sub big_ratio {
    my ( $numerator, $denominator ) = @_;
    $denominator //= '1';
    for my $pair ( [ 'numerator', $numerator ], [ 'denominator', $denominator ] ) {
        invalid( $pair->[0], 'must be a decimal integer' )->throw
            if !defined $pair->[1] || "$pair->[1]" !~ /\A[-+]?[0-9]+\z/xms;
    }
    no_value('the denominator is 0')->throw if Math::BigInt->new("$denominator")->is_zero;
    return Math::BigRat->new("$numerator/$denominator");
}

# A fraction text: an integer, or integer/integer with a nonzero denominator.
sub _ratio_text {
    my ( $name, $text ) = @_;
    invalid( $name, 'must be a decimal integer or a fraction of two' )->throw
        if !defined $text || "$text" !~ m{\A[-+]?[0-9]+(?:/[-+]?[0-9]+)?\z}xms;
    my ( $n, $d ) = split m{/}xms, "$text";
    return big_ratio( $n, $d // '1' );
}

sub big_ratio_quotient {
    my ( $x, $y ) = @_;
    my ( $p, $q ) = ( _ratio_text( 'x', $x ), _ratio_text( 'y', $y ) );
    no_value('division by zero')->throw if $q->is_zero;
    return $p / $q;
}

sub big_ratio_from_f64 {
    my ($x) = @_;
    invalid( 'x', 'must be finite' )->throw
        if !defined $x || $x != $x || $x == 9**9**9 || $x == -9**9**9;
    my $bits  = unpack 'Q>', pack 'd>', $x;
    my $field = ( $bits >> 52 ) & 0x7FF;
    my $frac  = $bits & ( ( 1 << 52 ) - 1 );
    my ( $m, $e ) = $field ? ( $frac | ( 1 << 52 ), $field - 1075 ) : ( $frac, -1074 );
    my $r = Math::BigRat->new( Math::BigInt->new("$m") );
    $r = $e >= 0 ? $r * Math::BigInt->new(2)->bpow($e) : $r / Math::BigInt->new(2)->bpow( -$e );
    return $bits >> 63 ? -$r : $r;
}

sub _bits { my ($n) = @_; return length( $n->as_bin ) - 2 }

# The nearest double, ties to even, with subnormals and overflow to infinity.
sub big_ratio_to_f64 {
    my ($r) = @_;
    invalid( 'r', 'must be a rational number' )->throw if !ref $r || !$r->isa('Math::BigRat');
    my $neg = $r->is_neg ? 1 : 0;
    my $n   = $r->numerator->copy->babs;
    my $d   = $r->denominator->copy;
    return $neg ? -0.0 : 0.0 if $n->is_zero;
    my $e = _bits($n) - _bits($d) - 53;    # q = n 2^-e / d has 53 or 54 bits
    $e = -1074 if $e + 52 < -1022 + 1 && $e < -1074;
    my ( $q, $rem, $den );

    for ( 1 .. 3 ) {
        $e = -1074 if $e < -1074;
        my ( $nn, $dd )
            = $e >= 0 ? ( $n->copy, $d->copy->blsft($e) ) : ( $n->copy->blsft( -$e ), $d->copy );
        ( $q, $rem ) = $nn->copy->bdiv($dd);
        $den = $dd;
        last if $e == -1074 || _bits($q) == 53;
        $e += _bits($q) - 53;
    }
    my $twice = $rem * 2;
    my $cmp   = $twice <=> $den;
    $q++ if $cmp > 0 || ( $cmp == 0 && $q->is_odd );
    if ( _bits($q) > 53 ) { $q->brsft(1); $e++ }
    return $neg ? -9**9**9 : 9**9**9 if $e + _bits($q) - 1 > 1023;
    my $v = POSIX::ldexp( $q->numify, $e );
    return $neg ? -$v : $v;
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Big - exact and checked Big functions

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(big_ratio); print big_ratio( 1, 3 ), "\n";

=head1 DESCRIPTION

Big fractions. C<big_ratio> reads two decimal integer strings. C<big_ratio_from_f64> gives the exact fraction of a double. C<big_ratio_to_f64> rounds to nearest, ties to even. All use C<Math::BigRat>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
