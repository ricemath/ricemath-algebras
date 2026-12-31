package Math::RiceMath::Algebras::Exact;
use 5.020;
## no critic (Modules::ProhibitMultiplePackages) -- The surd class is a small helper of this module.
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
use strict;
use warnings;
use Exporter                        qw(import);
use Math::BigRat                    ();
use Math::BigInt                    ();
use Math::RiceMath::Algebras::Error qw(invalid no_value);
use Math::RiceMath::Algebras::Cd    qw(basis_product);
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(surd ratio ratio_inverse mul_exact conj_exact norm_exact inverse_exact div_right_exact
    div_left_exact associator_exact);

# A quadratic coefficient a + b*sqrt(d) is a Surd object. The overloads give exact
# arithmetic to the Cayley-Dickson loops below.
package Math::RiceMath::Algebras::Exact::Surd;
use 5.020;
use strict;
use warnings;
use overload
    '+'   => sub { $_[0]->_new_like( $_[0]{a} + $_[1]{a}, $_[0]{b} + $_[1]{b} ) },
    '-'   => sub { $_[0]->_new_like( $_[0]{a} - $_[1]{a}, $_[0]{b} - $_[1]{b} ) },
    '*'   => sub { $_[0]->_mul( $_[1] ) },
    'neg' => sub { $_[0]->_new_like( -$_[0]{a}, -$_[0]{b} ) },
    '=='  => sub { $_[0]{a} == $_[1]{a} && $_[0]{b} == $_[1]{b} },
    '""'  => sub {"$_[0]{a},$_[0]{b}"};

sub _new_like { my ( $s, $a, $b ) = @_; return bless { d => $s->{d}, a => $a, b => $b }, ref $s }

sub _mul {
    my ( $x, $y ) = @_;
    return $x->_new_like( $x->{a} * $y->{a} + $x->{d} * $x->{b} * $y->{b},
        $x->{a} * $y->{b} + $x->{b} * $y->{a} );
}
sub is_zero { my ($s) = @_; return $s->{a}->is_zero && $s->{b}->is_zero }
sub parts   { my ($s) = @_; return ( $s->{a}->copy, $s->{b}->copy ) }

sub inv {
    my ($s) = @_;
    my $n = $s->{a} * $s->{a} - $s->{d} * $s->{b} * $s->{b};
    Math::RiceMath::Algebras::Error::no_value('the coefficient is 0')->throw if $n->is_zero;
    return $s->_new_like( $s->{a} / $n, -$s->{b} / $n );
}

package Math::RiceMath::Algebras::Exact;

sub ratio {
    my ($text) = @_;
    my $r = Math::BigRat->new( defined $text ? "$text" : 'NaN' );
    invalid( 'value', 'not a rational number' )->throw if $r->is_nan || $r->is_inf;
    return $r;
}

sub ratio_inverse {
    my ($value) = @_;
    my $r = ratio($value);
    no_value('the coefficient is 0')->throw if $r->is_zero;
    return $r->copy->binv;
}

sub _squarefree {
    my ($d) = @_;
    return 0 if $d == 0 || $d == 1;
    my $m = abs $d;
    for ( my $p = 2; $p * $p <= $m; $p++ ) { return 0 if $m % ( $p * $p ) == 0 }
    return 1;
}

sub surd {
    my ( $d, $a, $b ) = @_;
    invalid( 'D', 'must be square-free and neither zero nor one' )->throw
        if !defined $d || $d !~ /\A-?[0-9]+\z/xms || !_squarefree($d);
    return bless { d => $d + 0, a => ratio( $a // 0 ), b => ratio( $b // 0 ) },
        'Math::RiceMath::Algebras::Exact::Surd';
}

sub _check {
    my ( $sig, $name, $v ) = @_;
    invalid( $name, 'the length must be the dimension of the signature' )->throw
        if ref $v ne 'ARRAY' || @{$v} != $sig->dim;
    for my $x ( @{$v} ) {
        invalid( $name, 'a coefficient is not an exact number' )->throw
            if !ref $x
            || !( $x->isa('Math::BigRat') || $x->isa('Math::RiceMath::Algebras::Exact::Surd') );
    }
    return;
}

sub _out {
    my ( $sig, $out ) = @_;
    invalid( 'out', 'the output length must be at least the dimension of the signature' )->throw
        if ref $out ne 'ARRAY' || @{$out} < $sig->dim;
    return;
}

sub _zero { my ($x) = @_; return $x - $x }

sub _product {
    my ( $sig, $a, $b ) = @_;
    my @acc = map { _zero( $a->[0] ) } @{$a};
    for my $i ( 0 .. $#{$a} ) {
        for my $j ( 0 .. $#{$b} ) {
            my ( $s, $k ) = @{ basis_product( $sig, $i, $j ) };
            next if !$s;
            my $p = $a->[$i] * $b->[$j];
            $acc[$k] = $s > 0 ? $acc[$k] + $p : $acc[$k] - $p;
        }
    }
    return \@acc;
}

sub mul_exact {
    my ( $sig, $a, $b, $out ) = @_;
    _check( $sig, 'a', $a );
    _check( $sig, 'b', $b );
    _out( $sig, $out );
    my $r = _product( $sig, $a, $b );
    @{$out}[ 0 .. $#{$r} ] = @{$r};
    return;
}

sub conj_exact {
    my ( $sig, $a, $out ) = @_;
    _check( $sig, 'a', $a );
    _out( $sig, $out );
    @{$out}[ 0 .. $#{$a} ] = map { $_ ? -$a->[$_] : $a->[$_] } 0 .. $#{$a};
    return;
}

sub norm_exact {
    my ( $sig, $a ) = @_;
    _check( $sig, 'a', $a );
    my $acc = _zero( $a->[0] );
    for my $i ( 0 .. $#{$a} ) {
        my $w = $sig->weight($i);
        next if !$w;
        my $sq = $a->[$i] * $a->[$i];
        $acc = $w > 0 ? $acc + $sq : $acc - $sq;
    }
    return $acc;
}

sub _div {
    my ( $x, $n ) = @_;
    return $x * $n->inv if $n->isa('Math::RiceMath::Algebras::Exact::Surd');
    return $x / $n;
}

sub inverse_exact {
    my ( $sig, $a, $out ) = @_;
    _check( $sig, 'a', $a );
    _out( $sig, $out );
    my $n = norm_exact( $sig, $a );
    no_value('the norm is 0')->throw if $n->is_zero;
    @{$out}[ 0 .. $#{$a} ] = map { my $v = _div( $a->[$_], $n ); $_ ? -$v : $v } 0 .. $#{$a};
    return;
}

sub div_right_exact {
    my ( $sig, $a, $b, $out ) = @_;
    _check( $sig, 'a', $a );
    _check( $sig, 'b', $b );
    _out( $sig, $out );
    my @inv = (undef) x $sig->dim;
    inverse_exact( $sig, $b, \@inv );
    my $r = _product( $sig, $a, \@inv );
    @{$out}[ 0 .. $#{$r} ] = @{$r};
    return;
}

sub div_left_exact {
    my ( $sig, $a, $b, $out ) = @_;
    _check( $sig, 'a', $a );
    _check( $sig, 'b', $b );
    _out( $sig, $out );
    my @inv = (undef) x $sig->dim;
    inverse_exact( $sig, $b, \@inv );
    my $r = _product( $sig, \@inv, $a );
    @{$out}[ 0 .. $#{$r} ] = @{$r};
    return;
}

sub associator_exact {
    my ( $sig, $a, $b, $c, $out ) = @_;
    _check( $sig, 'a', $a );
    _check( $sig, 'b', $b );
    _check( $sig, 'c', $c );
    _out( $sig, $out );
    my $l = _product( $sig, _product( $sig, $a, $b ), $c );
    my $r = _product( $sig, $a, _product( $sig, $b, $c ) );
    @{$out}[ 0 .. $#{$l} ] = map { $l->[$_] - $r->[$_] } 0 .. $#{$l};
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Exact - exact and checked Exact functions

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(surd); print join( q{,}, surd( 2, 1, 1 )-E<gt>parts ), "\n";

=head1 DESCRIPTION

Exact arithmetic over the field of numbers a + b sqrt(D). C<surd>, C<ratio>, C<mul_exact>, C<conj_exact>, C<norm_exact>, C<inverse_exact>, C<div_right_exact>, C<div_left_exact> and C<associator_exact> use C<Math::BigRat>. Results are exact; no rounding occurs. Invalid inputs throw C<InvalidInput>; a zero norm throws C<NoValue>.

C<ratio_inverse($ratio)> returns a new exact reciprocal and throws C<NoValue> for zero.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
