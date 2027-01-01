package main;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Fixture row mapping reads best as a block.
use strict;
use warnings;
use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Fixture qw(read_table);
use Math::RiceMath::Algebras
    qw(Signature surd ratio ratio_inverse mul_exact inverse_exact div_right_exact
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

sub show {
    my ($v) = @_;
    return join q{;}, map { my ( $a, $b ) = $_->parts; "$a,$b" } @{$v};
}

# Exact quadratic coefficients: mul, inverse, both quotients, replayed from the fixture.
my $rows = read_table('coefficients.tsv');
for my $r ( @{$rows} ) {
    my $d   = $r->{d} || 2;
    my $sig = sig_of( $r->{gammas} );
    my $dim = $sig->dim;
    my ( $a, $b ) = ( elem( $d, $r->{a} ), elem( $d, $r->{b} ) );
    my @out  = (undef) x $dim;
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
        is( $error,        undef,                              "$r->{function} runs" );
        is( show( \@out ), show( elem( $d, $r->{expected} ) ), "$r->{function} $r->{gammas} d=$d" );
    }
}

# Big fractions.
for my $r ( @{ read_table('big.tsv') } ) {
    my $k = $r->{kind};
    my $got;
    if ( $k =~ /\A(?:add|sub|mul|quot|rem|gcd)\z/xms ) {
        my ( $x, $y ) = map { Math::BigInt->new($_) } @{$r}{qw(a b)};
        $got
            = $k eq 'add'  ? $x + $y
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

like( dies { surd( 4, 1, 1 ) }->message, qr/square-free/xms, 'a square radicand is invalid' );
is( big_ratio_to_f64( big_ratio( 1,               '1' . '0' x 400 ) ), 0, 'underflow gives zero' );
is( big_ratio_to_f64( big_ratio( '1' . '0' x 400, 1 ) ), 9**9**9, 'overflow gives infinity' );

# Given generated rational operands, when inverted, then the exact reciprocal preserves its input.
my $inverses = 0;
for my $r ( @{ read_table('big.tsv') } ) {
    next if $r->{kind} ne 'fdiv';
    my $value  = ratio( $r->{b} );
    my $before = "$value";
    is( ( $value * ratio_inverse($value) ) . q{}, '1',     'fixture rational inverse' );
    is( "$value",                                 $before, 'inverse leaves input unchanged' );
    $inverses++;
}
ok( $inverses > 0, 'rational inverse fixtures replayed' );
is( ( dies { ratio_inverse( ratio('0') ) } )->kind, 'NoValue', 'zero reciprocal' );
ok( dies { ratio_inverse('NaN') }, 'invalid reciprocal input' );

done_testing;

1;
