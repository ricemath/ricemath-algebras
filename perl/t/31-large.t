use 5.020;
use strict;
use warnings;
use Test2::V0;
use File::Spec ();
use Math::RiceMath::Algebras qw(
    large_work_len mul_large mul_large_fast mul_large_direct
    conj_large norm_large large_fast_multiplication_count large_multiplication_count
);

my $fixture = File::Spec->catfile( 'tests', 'fixtures', 'large.tsv' );
if ( !-f $fixture ) {
    $fixture = File::Spec->catfile( '..', 'tests', 'fixtures', 'large.tsv' );
}
open my $fh, '<', $fixture or die "cannot open $fixture: $!";
my $rows = 0;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{} || $line =~ /\A(?:\#|function\t)/xms;
    my @f  = split /\t/xms, $line;
    my $fn = $f[0];
    if ( $fn eq 'large_work_len' ) {
        is( large_work_len( 1 << $f[1] ), 0 + $f[6], "large_work_len $f[1]" );
    }
    else {
        my @g = map { 0 + $_ } split q{ }, $f[3];
        if ( $fn eq 'large_fast_multiplication_count' ) {
            is( large_fast_multiplication_count( \@g ), 0 + $f[6], "$fn $f[1] $f[2]" );
        }
        elsif ( $fn eq 'large_multiplication_count' ) {
            is( large_multiplication_count( \@g ), 0 + $f[6], "$fn $f[1] $f[2]" );
        }
        elsif ( $fn eq 'norm_large' ) {
            my @a = map { 0 + $_ } split q{ }, $f[4];
            ok( abs( norm_large( \@g, \@a ) - ( 0 + $f[6] ) ) <= 1e-9, "$fn $f[1] $f[2]" );
        }
        elsif ( $fn eq 'conj_large' ) {
            my @a    = map { 0 + $_ } split q{ }, $f[4];
            my @want = map { 0 + $_ } split q{ }, $f[6];
            my $got  = conj_large( \@g, \@a );
            my $ok   = @{$got} == @want;
            for my $i ( 0 .. $#want ) {
                $ok &&= abs( $got->[$i] - $want[$i] ) <= 1e-9;
            }
            ok( $ok, "$fn $f[1] $f[2]" );
        }
        else {
            my @a    = map { 0 + $_ } split q{ }, $f[4];
            my @b    = map { 0 + $_ } split q{ }, $f[5];
            my @want = map { 0 + $_ } split q{ }, $f[6];
            my $got
                = $fn eq 'mul_large'      ? mul_large( \@g, \@a, \@b )
                : $fn eq 'mul_large_fast' ? mul_large_fast( \@g, \@a, \@b )
                :                           mul_large_direct( \@g, \@a, \@b );
            my $ok = @{$got} == @want;
            for my $i ( 0 .. $#want ) {
                $ok &&= abs( $got->[$i] - $want[$i] ) <= 1e-9;
            }
            ok( $ok, "$fn $f[1] $f[2]" );
        }
    }
    $rows++;
}
close $fh or die "close failed: $!";
is( $rows, 162, 'replayed 162 rows of large.tsv' );

ok( dies { mul_large( [0], [ 1, 2 ], [ 3, 4 ] ) }, 'invalid gamma dies' );
ok( dies { large_multiplication_count( [] ) }, 'empty gammas dies' );

done_testing;
