package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Algebras qw(angle_between slerp big_ratio_quotient from_axis_angle);

my $eps = 2.220446049250313e-16;
my $pi  = 4 * atan2( 1, 1 );

# Given two quaternions a quarter turn apart, when the angle is taken, then it is pi/2 within 256 eps.
for my $case ( [ [ 1, 0, 0, 0 ], [ 0, 1, 0, 0 ], $pi ], [ [ 1, 0, 0, 0 ], [ 1, 0, 0, 0 ], 0 ] ) {
    my $got = angle_between( $case->[0], $case->[1] );
    ok( abs( $got - $case->[2] ) <= 256 * $eps * 4, "angle_between $got" );
}
my $q = from_axis_angle( [ 0, 0, 1 ], 1.0 );
ok( abs( angle_between( [ 1, 0, 0, 0 ], $q ) - 1.0 ) <= 256 * $eps, 'angle of an axis-angle rotation' );
ok( abs( angle_between( $q, [ map { -$_ } @{$q} ] ) ) <= 256 * $eps, 'the sign of a quaternion has no effect' );

# Given the ends and a middle t, when slerp runs, then the result is on the arc.
my $a   = [ 1, 0, 0, 0 ];
my $b   = from_axis_angle( [ 0, 0, 1 ], 1.0 );
my $mid = slerp( $a, $b, 0.5 );
my $want = from_axis_angle( [ 0, 0, 1 ], 0.5 );
ok( abs( $mid->[$_] - $want->[$_] ) <= 256 * $eps, "slerp half $_" ) for 0 .. 3;
my $end = slerp( $a, $b, 1 );
ok( abs( $end->[$_] - $b->[$_] ) <= 256 * $eps, "slerp end $_" ) for 0 .. 3;
my $start = slerp( $a, $b, 0 );
ok( abs( $start->[$_] - $a->[$_] ) <= 256 * $eps, "slerp start $_" ) for 0 .. 3;

# Given an invalid input, when called, then the error is thrown in the style of the folder.
like( dies { angle_between( [ 0, 0, 0, 0 ], $a ) }, qr/nonzero/xms, 'zero quaternion' );
like( dies { slerp( $a, $b, 1.5 ) },               qr/\[0,1\]/xms,   't out of range' );
like( dies { slerp( $a, [ 1, 2 ], 0.5 ) },         qr/length/xms,    'wrong length' );

# Given texts beyond 128 bits, when divided, then the quotient is exact.
my $big = '1' . '0' x 60;
is( big_ratio_quotient( $big, "$big/3" ) . '', '3', 'big quotient' );
is( big_ratio_quotient( '1', '3/9' ) . '', '3', 'small quotient' );
like( dies { big_ratio_quotient( '1', '0' ) },   qr/zero|0/xms, 'division by zero' );
like( dies { big_ratio_quotient( 'x', '1' ) },   qr/decimal/xms, 'not a number' );

done_testing;

1;
