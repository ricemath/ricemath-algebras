package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Fixture                  qw(read_table);
use Math::RiceMath::Algebras qw(rotate rotation_to_matrix from_axis_angle from_rotation_vector
    from_euler to_euler to_axis_angle to_rotation_vector rotation_from_matrix mean_rotation);

my $eps = 2.220446049250313e-16;

sub list {
    my ($t) = @_;
    return [ map { $_ + 0 } split /;/xms, $t ];
}

# Given an oracle row, the result lies within 256 eps max(1,|o|); a quaternion may have either sign.
sub in_bound {
    my ( $got, $want, $quat ) = @_;
    for my $s ( $quat ? ( 1, -1 ) : (1) ) {
        my $ok = 1;
        for my $i ( 0 .. $#{$want} ) {
            my $bound = 256 * $eps * ( abs $want->[$i] > 1 ? abs $want->[$i] : 1 );
            $ok = 0 if abs( $s * $got->[$i] - $want->[$i] ) > $bound;
        }
        return 1 if $ok;
    }
    return 0;
}

my %run = (
    rotate => sub {
        my ( $q, $v ) = map { list($_) } split /[|]/xms, $_[0];
        return rotate( $q, $v );
    },
    rotation_to_matrix => sub { return rotation_to_matrix( list( $_[0] ) ) },
    from_axis_angle    => sub {
        my ( $a, $t ) = split /[|]/xms, $_[0];
        return from_axis_angle( list($a), $t + 0 );
    },
    from_rotation_vector => sub { return from_rotation_vector( list( $_[0] ) ) },
);

my $count = 0;
for my $r ( @{ read_table('rotation.tsv') } ) {
    my $f    = $run{ $r->{function} } or next;
    my $got  = $f->( $r->{args} );
    my $quat = $r->{function} =~ /\Afrom_/xms;
    ok( in_bound( $got, list( $r->{o} ), $quat ), "$r->{function} $r->{args}" );
    $count++;
}
ok( $count > 20, 'replayed the fixture rows' );

like( dies { rotate( [ 0, 0, 0, 0 ], [ 1, 0, 0 ] ) },
    qr/nonzero/xms, 'zero quaternion is rejected' );
like( dies { rotate( [ 1, 0, 0, 0 ], [ 9**9**9, 0, 0 ] ) },
    qr/finite/xms, 'infinite vector is rejected' );
is( rotate( [ 1, 0, 0, 0 ], [ 1, 2, 3 ] ), [ 1, 2, 3 ], 'identity keeps a vector' );

# Given generated rotation rows, when converted back, then the rotation agrees with the oracle.
my %orders;
for my $r ( @{ read_table('rotation.tsv') } ) {
    my $f    = $r->{function};
    my $want = list( $r->{o} );
    if ( $f =~ /\Afrom_euler_([xyz]{3})\z/xms ) {
        my $order = $1;
        $orders{$order}++;
        ok( in_bound( from_euler( list( $r->{args} ), $order ), $want, 1 ), $f );
        my ( $angles, $lock ) = to_euler( $want, $order );
        ok( in_bound( from_euler( $angles, $order ), $want, 1 ), "to_euler $order" );
        ok( !$lock, "$order fixture is away from lock" );
    }
    elsif ( $f eq 'rotation_to_matrix' ) {
        ok( in_bound( rotation_to_matrix( rotation_from_matrix($want) ), $want, 0 ),
            'matrix fixture inverse' );
    }
    elsif ( $f eq 'from_axis_angle' ) {
        my ( $axis, $angle ) = to_axis_angle($want);
        ok( in_bound( from_axis_angle( $axis, $angle ), $want, 1 ), 'axis fixture inverse' );
    }
    elsif ( $f eq 'from_rotation_vector' ) {
        ok( in_bound( from_rotation_vector( to_rotation_vector($want) ), $want, 1 ),
            'vector fixture inverse' );
    }
    elsif ( $f eq 'mean_rotation' ) {
        my ( $a, $b, $weights ) = map { list($_) } split /[|]/xms, $r->{args};
        ok( in_bound( mean_rotation( [ $a, $b ], $weights ), $want, 1 ), 'mean fixture' );
    }
}
is( scalar keys %orders, 12, 'all twelve Euler orders replayed' );

# Given singular rotations, when extracted, then the lock flag is set and the last angle is zero.
my $pi = 4 * atan2( 1, 1 );
for my $order ( sort keys %orders ) {
    my $middle = substr( $order, 0, 1 ) eq substr( $order, 2, 1 ) ? 0 : $pi / 2;
    my $q      = from_euler( [ 0.3, $middle, -0.7 ], $order );
    my ( $angles, $lock ) = to_euler( $q, $order );
    ok( $lock,                                            "$order gimbal lock" );
    ok( abs( $angles->[2] ) <= $eps,                      "$order last angle is zero" );
    ok( in_bound( from_euler( $angles, $order ), $q, 1 ), "$order locked reconstruction" );
}
for my $q ( [ 1, 0, 0, 0 ], [ -1, 0, 0, 0 ], [ 0, 1, 0, 0 ], [ 0, 0, 1, 0 ], [ 0, 0, 0, 1 ] ) {
    ok( in_bound( rotation_from_matrix( rotation_to_matrix($q) ), $q, 1 ),
        'matrix diagonal branches' );
    ok( in_bound( from_rotation_vector( to_rotation_vector($q) ), $q, 1 ),
        'identity or half turn' );
}

# Given invalid inputs, when converted, then the established checked errors are thrown.
ok( dies { from_euler( [ 1, 2, 3 ], 'xxx' ) },                       'invalid order' );
ok( dies { from_euler( [ 1, 2 ], 'xyz' ) },                          'wrong angle length' );
ok( dies { to_axis_angle( [ 0, 0, 0, 0 ] ) },                        'zero quaternion' );
ok( dies { to_rotation_vector( [ 9**9**9, 0, 0, 0 ] ) },             'infinite quaternion' );
ok( dies { rotation_from_matrix( [ (0) x 9 ] ) },                    'nonorthogonal matrix' );
ok( dies { rotation_from_matrix( [ -1, 0, 0, 0, 1, 0, 0, 0, 1 ] ) }, 'reflection' );
ok( dies { mean_rotation( [], [] ) },                                'empty mean' );
ok( dies { mean_rotation( [ [ 1, 0, 0, 0 ] ], [] ) },                'mismatched weights' );
ok( dies { mean_rotation( [ [ 1, 0, 0, 0 ] ], [-1] ) },              'negative weight' );
ok( dies { mean_rotation( [ [ 1, 0, 0, 0 ] ], [0] ) },               'zero total weight' );
ok( in_bound(
        mean_rotation( [ [ 1, 0, 0, 0 ], [ -1, 0, 0, 0 ] ], [ 1e308, 1e308 ] ),
        [ 1, 0, 0, 0 ], 1
    ),
    'scaled weights and sign invariance'
);
ok( in_bound( mean_rotation( [ [ 0, 1, 0, 0 ] ], [1] ), [ 0, 1, 0, 0 ], 1 ),
    'mean orthogonal to real axis' );

done_testing;

1;
