package main;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Fixture row mapping reads best as a block.
## no critic (ControlStructures::ProhibitCascadingIfElse) -- Fixture kind dispatch is a flat list.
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

sub show {
    my ($v) = @_;
    return join q{;}, map { my ( $a, $b ) = $_->parts; "$a,$b" } @{$v};
}

# Sedenion zero divisors.
sub ints_of {
    my ($t) = @_;
    return [ map { 0 + $_ } split /;/xms, $t ];
}
my $sed = Signature()->SEDENION;
for my $r ( @{ read_table('sedenion.tsv') } ) {
    my ( $f, $v ) = ( $r->{function}, $r->{args} eq q{-} ? undef : ints_of( $r->{args} ) );
    my $want = $r->{o};
    if ( $f eq 'zero_divisor_planes' ) {
        is( join( q{;}, map { @{$_} } zero_divisor_planes() ), $want, 'planes' );
    }
    elsif ( $f eq 'zero_divisor_quartic' ) {
        is( zero_divisor_quartic($v), $want, "$f $r->{case}" );
    }
    elsif ( $f eq 'left_determinant' ) { is( left_determinant($v), $want, "$f $r->{case}" ) }
    elsif ( $f eq 'is_zero_divisor' )  { is( is_zero_divisor($v),  $want, "$f $r->{case}" ) }
    elsif ( $f eq 'is_zero_divisor_float' ) {
        is( is_zero_divisor_float($v), $want, "$f $r->{case}" );
    }
    else {
        my @out = (undef) x 16;
        my $n   = $f eq 'annihilator' ? annihilator( $v, \@out ) : annihilator_float( $v, \@out );
        is( $n, $want, "$f $r->{case} dimension" );
        for my $w ( @out[ 0 .. $n - 1 ] ) {
            my @p = (9) x 16;
            mul( $sed, $v, $w, \@p );
            is( \@p, [ (0) x 16 ], "$f $r->{case} v * w = 0" );
        }
    }
}

is( dies { zero_divisor_quartic( [ (0) x 15 ] ) }->kind, 'InvalidInput', 'short element' );
is( dies { zero_divisor_quartic( [ (4611686018427387904) x 16 ] ) }->kind, 'NoValue', 'overflow' );

done_testing;

1;
