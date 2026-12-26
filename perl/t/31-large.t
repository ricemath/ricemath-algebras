package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec               ();
use Math::RiceMath::Algebras qw(
    large_work_len mul_large mul_large_fast mul_large_direct
    conj_large norm_large large_fast_multiplication_count large_multiplication_count
);

my $fixture = File::Spec->catfile( 'tests', 'fixtures', 'large.tsv' );
if ( !-f $fixture ) {
    $fixture = File::Spec->catfile( '..', 'tests', 'fixtures', 'large.tsv' );
}
my @lines;
{
    open my $fh, '<', $fixture or croak "cannot open $fixture: $!";
    @lines = <$fh>;
    close $fh or croak "close failed: $!";
}

sub nums {
    return [ map { 0 + $_ } split q{ }, shift ];
}

sub same {
    my ( $got, $want ) = @_;
    my $ok = @{$got} == @{$want};
    for my $i ( 0 .. $#{$want} ) {
        $ok &&= abs( $got->[$i] - $want->[$i] ) <= 1e-9;
    }
    return $ok;
}

my %mul = (
    mul_large        => \&mul_large,
    mul_large_fast   => \&mul_large_fast,
    mul_large_direct => \&mul_large_direct,
);
my %count = (
    large_fast_multiplication_count => \&large_fast_multiplication_count,
    large_multiplication_count      => \&large_multiplication_count,
);

my $check_mul = sub {
    my ( $f, $fn, $name ) = @_;
    ok( same( $mul{$fn}->( nums( $f->[3] ), nums( $f->[4] ), nums( $f->[5] ) ), nums( $f->[6] ) ),
        $name );
    return;
};
my $check_count = sub {
    my ( $f, $fn, $name ) = @_;
    is( $count{$fn}->( nums( $f->[3] ) ), 0 + $f->[6], $name );
    return;
};
my %check_for = (
    large_work_len => sub {
        my ( $f, $fn, $name ) = @_;
        is( large_work_len( 1 << $f->[1] ), 0 + $f->[6], $name );
        return;
    },
    norm_large => sub {
        my ( $f, $fn, $name ) = @_;
        ok( abs( norm_large( nums( $f->[3] ), nums( $f->[4] ) ) - ( 0 + $f->[6] ) ) <= 1e-9,
            $name );
        return;
    },
    conj_large => sub {
        my ( $f, $fn, $name ) = @_;
        ok( same( conj_large( nums( $f->[3] ), nums( $f->[4] ) ), nums( $f->[6] ) ), $name );
        return;
    },
    large_fast_multiplication_count => $check_count,
    large_multiplication_count      => $check_count,
);

my $rows = 0;
for my $line (@lines) {
    chomp $line;
    my @f  = split /\t/xms, $line;
    my $fn = $f[0];
    next if !defined $fn || $fn eq q{} || substr( $fn, 0, 1 ) eq q{#} || $fn eq 'function';
    my $name  = "$fn $f[1] " . ( $f[2] // q{} );
    my $check = $check_for{$fn} // $check_mul;
    $check->( \@f, $fn, $name );
    $rows++;
}
is( $rows, 162, 'replayed 162 rows of large.tsv' );

ok( dies { mul_large( [0], [ 1, 2 ], [ 3, 4 ] ) }, 'invalid gamma dies' );
ok( dies { large_multiplication_count( [] ) },     'empty gammas dies' );

done_testing;

1;
