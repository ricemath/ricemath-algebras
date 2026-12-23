package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Fixture                  qw(read_table);
use Math::RiceMath::Algebras qw(Signature surd ratio mul_exact inverse_exact div_right_exact
    div_left_exact big_ratio big_ratio_from_f64 big_ratio_to_f64 zero_divisor_quartic
    left_determinant is_zero_divisor is_zero_divisor_float annihilator annihilator_float
    zero_divisor_planes mul);

sub sig_of {
    my ($text) = @_;
    return Signature()->new( $text eq q{-} ? [] : [ split /,/xms, $text ] );
}

sub elem {
    my ( $d, $text ) = @_;
    return [ map { my ( $a, $b ) = split /,/xms; surd( $d, $a, $b ) } split /;/xms, $text ];
}

sub show { my ($v) = @_; return join q{;}, map { my ( $a, $b ) = $_->parts; "$a,$b" } @{$v} }

# Exact quadratic coefficients: mul, inverse, both quotients, replayed from the fixture.
my $rows = read_table('coefficients.tsv');
for my $r ( @{$rows} ) {
    my $d   = $r->{d} || 2;
    my $sig = sig_of( $r->{gammas} );
    my $dim = $sig->dim;
    my ( $a, $b ) = ( elem( $d, $r->{a} ), elem( $d, $r->{b} ) );
    my @out = (undef) x $dim;
    my %call = (
        mul             => sub { mul_exact( $sig, $a, $b, \@out ) },
        inverse_exact   => sub { inverse_exact( $sig, $b, \@out ) },
        div_right_exact => sub { div_right_exact( $sig, $a, $b, \@out ) },
        div_left_exact  => sub { div_left_exact( $sig, $a, $b, \@out ) },
    );
    my $error = dies { $call{ $r->{function} }->() };
    if ( $r->{expected} eq 'NoValue' ) {
        is( $error->kind, 'NoValue', "$r->{function} $r->{gammas} NoValue" );
    }
    else {
        is( $error, undef, "$r->{function} runs" );
        is( show( \@out ), show( elem( $d, $r->{expected} ) ), "$r->{function} $r->{gammas} d=$d" );
    }
}

# Big fractions.
for my $r ( @{ read_table('big.tsv') } ) {
    my $k = $r->{kind};
    my $got;
    if ( $k =~ /\A(?:add|sub|mul|quot|rem|gcd)\z/xms ) {
        my ( $x, $y ) = map { Math::BigInt->new($_) } @{$r}{qw(a b)};
        $got = $k eq 'add' ? $x + $y
            : $k eq 'sub'  ? $x - $y
            : $k eq 'mul'  ? $x * $y
            : $k eq 'quot' ? $x->copy->btdiv($y)
            : $k eq 'rem'  ? $x->copy->btmod($y)
            :                Math::BigInt::bgcd( $x, $y );
        $got = "$got";
    }
    elsif ( $k =~ /\Af(add|sub|mul|div)\z/xms ) {
        my ( $x, $y ) = map { big_ratio( split m{/}xms ) } @{$r}{qw(a b)};
        my $v = $k eq 'fadd' ? $x + $y : $k eq 'fsub' ? $x - $y : $k eq 'fmul' ? $x * $y : $x / $y;
        $got = $v->numerator . q{/} . $v->denominator;
    }
    elsif ( $k eq 'f64_exact' ) {
        my $v = big_ratio_from_f64( unpack 'd>', pack 'H16', $r->{a} );
        $got = $v->numerator . q{/} . $v->denominator;
    }
    else {
        my ( $n, $d ) = split m{/}xms, $r->{a};
        $got = unpack 'H16', pack 'd>', big_ratio_to_f64( big_ratio( $n, $d ) );
    }
    is( $got, $r->{expected}, "$k $r->{a} $r->{b}" );
}

# Sedenion zero divisors.
sub ints_of { my ($t) = @_; return [ map { 0 + $_ } split /;/xms, $t ] }
my $sed = Signature()->SEDENION;
for my $r ( @{ read_table('sedenion.tsv') } ) {
    my ( $f, $v ) = ( $r->{function}, $r->{args} eq q{-} ? undef : ints_of( $r->{args} ) );
    my $want = $r->{o};
    if ( $f eq 'zero_divisor_planes' ) {
        is( join( q{;}, map { @{$_} } zero_divisor_planes() ), $want, 'planes' );
    }
    elsif ( $f eq 'zero_divisor_quartic' ) { is( zero_divisor_quartic($v), $want, "$f $r->{case}" ) }
    elsif ( $f eq 'left_determinant' )     { is( left_determinant($v),     $want, "$f $r->{case}" ) }
    elsif ( $f eq 'is_zero_divisor' )      { is( is_zero_divisor($v),      $want, "$f $r->{case}" ) }
    elsif ( $f eq 'is_zero_divisor_float' ) { is( is_zero_divisor_float($v), $want, "$f $r->{case}" ) }
    else {
        my @out = (undef) x 16;
        my $n = $f eq 'annihilator' ? annihilator( $v, \@out ) : annihilator_float( $v, \@out );
        is( $n, $want, "$f $r->{case} dimension" );
        for my $w ( @out[ 0 .. $n - 1 ] ) {
            my @p = (9) x 16;
            mul( $sed, $v, $w, \@p );
            is( \@p, [ (0) x 16 ], "$f $r->{case} v * w = 0" );
        }
    }
}

# Edge cases.
like( dies { surd( 4, 1, 1 ) }->message, qr/square-free/xms, 'a square radicand is invalid' );
is( dies { zero_divisor_quartic( [ (0) x 15 ] ) }->kind, 'InvalidInput', 'short element' );
is( dies { zero_divisor_quartic( [ ( 4611686018427387904 ) x 16 ] ) }->kind, 'NoValue', 'overflow' );
is( big_ratio_to_f64( big_ratio( 1, '1' . '0' x 400 ) ), 0, 'underflow gives zero' );
is( big_ratio_to_f64( big_ratio( '1' . '0' x 400, 1 ) ), 9**9**9, 'overflow gives infinity' );

done_testing;
