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

done_testing;

1;
