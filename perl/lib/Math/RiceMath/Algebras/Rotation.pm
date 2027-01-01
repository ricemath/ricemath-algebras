package Math::RiceMath::Algebras::Rotation;
use 5.020;
use strict;
use warnings;
use Exporter                        qw(import);
use Math::RiceMath::Algebras::Error qw(invalid no_value);
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(rotate rotation_to_matrix from_axis_angle from_rotation_vector angle_between slerp
    to_axis_angle to_rotation_vector rotation_from_matrix from_euler to_euler mean_rotation);

my $INF = 9**9**9;

sub _fin {
    my ($x) = @_;
    no_value('arithmetic overflow')->throw if $x != $x || $x == $INF || $x == -$INF;
    return $x;
}

sub _check {
    my ( $name, $v, $n ) = @_;
    invalid( $name, "the length must be $n" )->throw if ref $v ne 'ARRAY' || @{$v} != $n;
    for my $x ( @{$v} ) {
        invalid( $name, 'must be finite' )->throw
            if !defined $x || $x != $x || $x == $INF || $x == -$INF;
    }
    return;
}

# Scaled unit vector; the same steps as the Rust function unit.
sub _unit {
    my ( $name, $v, $n ) = @_;
    _check( $name, $v, $n );
    my $scale = 0;
    for my $x ( @{$v} ) { $scale = abs $x if abs $x > $scale }
    invalid( $name, 'must have nonzero length' )->throw if $scale <= 0;
    my ( @out, $square );
    $square = 0;
    for my $x ( @{$v} ) {
        my $d = _fin( $x / $scale );
        push @out, $d;
        $square = _fin( $square + _fin( $d * $d ) );
    }
    my $length = sqrt $square;
    return [ map { _fin( $_ / $length ) } @out ];
}

sub rotation_to_matrix {
    my ($q) = @_;
    my ( $w, $x, $y, $z )               = @{ _unit( 'q', $q, 4 ) };
    my ( $xx, $yy, $zz, $xy, $xz, $yz ) = ( $x * $x, $y * $y, $z * $z, $x * $y, $x * $z, $y * $z );
    my ( $wx, $wy, $wz )                = ( $w * $x, $w * $y, $w * $z );
    return [
        map { _fin($_) } 1 - 2 * ( $yy + $zz ),
        2 * ( $xy - $wz ),
        2 * ( $xz + $wy ),
        2 * ( $xy + $wz ),
        1 - 2 * ( $xx + $zz ),
        2 * ( $yz - $wx ),
        2 * ( $xz - $wy ),
        2 * ( $yz + $wx ),
        1 - 2 * ( $xx + $yy ),
    ];
}

sub rotate {
    my ( $q, $v ) = @_;
    my $m = rotation_to_matrix( _unit( 'q', $q, 4 ) );
    _check( 'v', $v, 3 );
    my @out;
    for my $r ( 0 .. 2 ) {
        my $s = 0;
        $s = _fin( $s + _fin( $m->[ 3 * $r + $_ ] * $v->[$_] ) ) for 0 .. 2;
        push @out, $s;
    }
    return \@out;
}

sub from_axis_angle {
    my ( $axis, $angle ) = @_;
    my ( $x, $y, $z ) = @{ _unit( 'axis', $axis, 3 ) };
    _check( 'angle', [$angle], 1 );
    my $half = _fin( $angle * 0.5 );
    my $s    = sin $half;
    return [ cos $half, map { _fin( $_ * $s ) } $x, $y, $z ];
}

sub _hypot3 {
    my ($v) = @_;
    my $scale = 0;
    for my $x ( @{$v} ) { $scale = abs $x if abs $x > $scale }
    return 0 if !$scale;
    my $s = 0;
    $s += ( $_ / $scale )**2 for @{$v};
    return _fin( $scale * sqrt $s );
}

sub from_rotation_vector {
    my ($v) = @_;
    _check( 'vector', $v, 3 );
    my $angle = _hypot3($v);
    my $eps   = 2.220446049250313e-16;
    return _unit( 'vector', [ 1, map { $_ * 0.5 } @{$v} ], 4 ) if $angle <= sqrt $eps;
    return from_axis_angle( $v, $angle );
}

# Relative rotation conj(a) * b of two unit quaternions (w x y z).
sub _relative {
    my ( $a, $b )             = @_;
    my ( $aw, $ax, $ay, $az ) = @{$a};
    my ( $bw, $bx, $by, $bz ) = @{$b};
    ( $ax, $ay, $az ) = ( -$ax, -$ay, -$az );
    return [
        map { _fin($_) } $aw * $bw - $ax * $bx - $ay * $by - $az * $bz,
        $aw * $bx + $ax * $bw + $ay * $bz - $az * $by,
        $aw * $by - $ax * $bz + $ay * $bw + $az * $bx,
        $aw * $bz + $ax * $by - $ay * $bx + $az * $bw,
    ];
}

sub angle_between {
    my ( $a, $b ) = @_;
    my $r = _relative( _unit( 'a', $a, 4 ), _unit( 'b', $b, 4 ) );
    return _fin( 2 * atan2( _hypot3( [ @{$r}[ 1 .. 3 ] ] ), abs $r->[0] ) );
}

sub slerp {
    my ( $a, $b, $t ) = @_;
    my ( $ua, $ub ) = ( _unit( 'a', $a, 4 ), _unit( 'b', $b, 4 ) );
    _check( 't', [$t], 1 );
    invalid( 't', 'must be in [0,1]' )->throw if $t < 0 || $t > 1;
    my $r = _relative( $ua, $ub );
    $r = [ map { -$_ } @{$r} ] if $r->[0] < 0;
    my @xyz   = @{$r}[ 1 .. 3 ];
    my $n     = _hypot3( \@xyz );
    my $angle = 2 * atan2( $n, $r->[0] );
    my $rel   = $n > 0 ? from_axis_angle( \@xyz, $angle * $t ) : [ 1, 0, 0, 0 ];
    my ( $aw, $ax, $ay, $az ) = @{$ua};
    my ( $bw, $bx, $by, $bz ) = @{$rel};
    return _unit(
        'q',
        [   $aw * $bw - $ax * $bx - $ay * $by - $az * $bz,
            $aw * $bx + $ax * $bw + $ay * $bz - $az * $by,
            $aw * $by - $ax * $bz + $ay * $bw + $az * $bx,
            $aw * $bz + $ax * $by - $ay * $bx + $az * $bw,
        ],
        4
    );
}

sub to_axis_angle {
    my ($q) = @_;
    my $u = _unit( 'q', $q, 4 );
    $u = [ map { -$_ } @{$u} ] if $u->[0] < 0;
    my $v      = [ @{$u}[ 1 .. 3 ] ];
    my $length = _hypot3($v);
    return ( [ 1, 0, 0 ],         0 ) if !$length;
    return ( _unit( 'q', $v, 3 ), _fin( 2 * atan2( $length, $u->[0] ) ) );
}

sub to_rotation_vector {
    my ($q) = @_;
    my ( $axis, $angle ) = to_axis_angle($q);
    return [ map { _fin( $_ * $angle ) } @{$axis} ];
}

sub rotation_from_matrix {
    my ($m) = @_;
    _check( 'matrix', $m, 9 );
    my $tol = 128 * 2**-52;
    for my $i ( 0 .. 2 ) {
        for my $j ( 0 .. 2 ) {
            my $dot = 0;
            $dot = _fin( $dot + _fin( $m->[ 3 * $i + $_ ] * $m->[ 3 * $j + $_ ] ) ) for 0 .. 2;
            invalid( 'matrix', 'must be a proper rotation' )->throw
                if abs( $dot - ( $i == $j ? 1 : 0 ) ) > $tol;
        }
    }
    my ( $a, $b, $c, $d, $e, $f, $g, $h, $i ) = @{$m};
    my $det = $a * ( $e * $i - $f * $h ) - $b * ( $d * $i - $f * $g ) + $c * ( $d * $h - $e * $g );
    invalid( 'matrix', 'must have determinant one' )->throw if abs( $det - 1 ) > $tol;
    my @v       = ( 1 + $a + $e + $i, 1 + $a - $e - $i, 1 - $a + $e - $i, 1 - $a - $e + $i );
    my $largest = 0;
    for my $k ( 1 .. 3 ) { $largest = $k if $v[$k] > $v[$largest] }
    my $s    = 2 * sqrt $v[$largest];
    my $main = $s * 0.25;
    my @q;
    if    ( $largest == 0 ) { @q = ( $main, ( $h - $f ) / $s, ( $c - $g ) / $s, ( $d - $b ) / $s ) }
    elsif ( $largest == 1 ) { @q = ( ( $h - $f ) / $s, $main, ( $b + $d ) / $s, ( $c + $g ) / $s ) }
    elsif ( $largest == 2 ) { @q = ( ( $c - $g ) / $s, ( $b + $d ) / $s, $main, ( $f + $h ) / $s ) }
    else                    { @q = ( ( $d - $b ) / $s, ( $c + $g ) / $s, ( $f + $h ) / $s, $main ) }
    return _unit( 'matrix', \@q, 4 );
}

my %AXES = (
    xyz => [ 0, 1, 2, 0, 0 ],
    xzy => [ 0, 2, 1, 1, 0 ],
    yxz => [ 1, 0, 2, 1, 0 ],
    yzx => [ 1, 2, 0, 0, 0 ],
    zxy => [ 2, 0, 1, 0, 0 ],
    zyx => [ 2, 1, 0, 1, 0 ],
    xyx => [ 0, 1, 2, 0, 1 ],
    xzx => [ 0, 2, 1, 1, 1 ],
    yxy => [ 1, 0, 2, 1, 1 ],
    yzy => [ 1, 2, 0, 0, 1 ],
    zxz => [ 2, 0, 1, 0, 1 ],
    zyz => [ 2, 1, 0, 1, 1 ],
);

sub _axes {
    my ($order) = @_;
    invalid( 'order', 'must name one of the twelve Euler orders' )->throw
        if !defined $order || ref $order || !exists $AXES{ lc $order };
    return @{ $AXES{ lc $order } };
}

sub from_euler {
    my ( $angles, $order ) = @_;
    _check( 'angles', $angles, 3 );
    my ( $i, $j, $k, undef, $repeated ) = _axes($order);
    my @axes = ( $i, $j, $repeated ? $i : $k );
    my $q    = [ 1, 0, 0, 0 ];
    for my $n ( 0 .. 2 ) {
        my @axis = (0) x 3;
        $axis[ $axes[$n] ] = 1;
        my $r    = from_axis_angle( \@axis, $angles->[$n] );
        my $conj = [ $r->[0], map { -$_ } @{$r}[ 1 .. 3 ] ];
        $q = _relative( $conj, $q );
    }
    return _unit( 'angles', $q, 4 );
}

sub to_euler {
    my ( $q, $order ) = @_;
    my $matrix = rotation_to_matrix($q);
    my $m      = sub { return $matrix->[ 3 * $_[0] + $_[1] ] };
    my ( $i, $j, $k, $odd, $repeated ) = _axes($order);
    my $measure
        = $repeated
        ? _hypot3( [ $m->( $i, $j ), $m->( $i, $k ), 0 ] )
        : _hypot3( [ $m->( $i, $i ), $m->( $j, $i ), 0 ] );
    my $lock = $measure <= 16 * 2**-52;
    my ( $first, $middle, $third );
    $middle = $repeated ? atan2( $measure, $m->( $i, $i ) ) : atan2( -$m->( $k, $i ), $measure );
    if    ($lock) { ( $first, $third ) = ( atan2( -$m->( $j, $k ), $m->( $j, $j ) ), 0 ) }
    elsif ($repeated) {
        ( $first, $third )
            = ( atan2( $m->( $i, $j ), $m->( $i, $k ) ), atan2( $m->( $j, $i ), -$m->( $k, $i ) ) );
    }
    else {
        ( $first, $third )
            = ( atan2( $m->( $k, $j ), $m->( $k, $k ) ), atan2( $m->( $j, $i ), $m->( $i, $i ) ) );
    }
    return ( [ map { $odd ? -$_ : $_ } $first, $middle, $third ], $lock ? 1 : 0 );
}

# Jacobi rotations of the symmetric weighted quaternion outer-product matrix.
sub _jacobi {
    my ( $m, $v, $p, $q ) = @_;
    my $off = $m->[ 4 * $p + $q ];
    return if abs($off) <= 2**-52;
    my $angle = 0.5 * atan2( 2 * $off, $m->[ 4 * $q + $q ] - $m->[ 4 * $p + $p ] );
    my ( $c, $s ) = ( cos($angle), sin($angle) );
    for my $k ( 0 .. 3 ) {
        for my $mat ( $m, $v ) {
            my ( $x, $y ) = @{$mat}[ 4 * $k + $p, 4 * $k + $q ];
            @{$mat}[ 4 * $k + $p, 4 * $k + $q ] = ( $c * $x - $s * $y, $s * $x + $c * $y );
        }
    }
    for my $k ( 0 .. 3 ) {
        my ( $x, $y ) = @{$m}[ 4 * $p + $k, 4 * $q + $k ];
        @{$m}[ 4 * $p + $k, 4 * $q + $k ] = ( $c * $x - $s * $y, $s * $x + $c * $y );
    }
    $m->[ 4 * $p + $q ] = $m->[ 4 * $q + $p ] = 0;
    return;
}

sub mean_rotation {
    my ( $quats, $weights ) = @_;
    invalid( 'weights', 'one weight per quaternion, nonempty' )->throw
        if ref $quats ne 'ARRAY'
        || ref $weights ne 'ARRAY'
        || !@{$quats}
        || @{$quats} != @{$weights};
    _check( 'weights', $weights, scalar @{$quats} );
    my $scale = 0;
    for my $w ( @{$weights} ) {
        invalid( 'weights', 'must be nonnegative' )->throw if $w < 0;
        $scale = $w                                        if $w > $scale;
    }
    invalid( 'weights', 'must have positive sum' )->throw if !$scale;
    my $total = 0;
    $total = _fin( $total + $_ / $scale ) for @{$weights};
    my @m = (0) x 16;
    for my $n ( 0 .. $#{$quats} ) {
        my $q = _unit( 'quaternions', $quats->[$n], 4 );
        my $w = ( $weights->[$n] / $scale ) / $total;
        for my $i ( 0 .. 3 ) {
            for my $j ( 0 .. 3 ) {
                $m[ 4 * $i + $j ] = _fin( $m[ 4 * $i + $j ] + $w * $q->[$i] * $q->[$j] );
            }
        }
    }
    my @v = (0) x 16;
    $v[ 5 * $_ ] = 1 for 0 .. 3;
    for ( 1 .. 32 ) {
        for my $p ( 0 .. 3 ) {
            for my $q ( $p + 1 .. 3 ) { _jacobi( \@m, \@v, $p, $q ) }
        }
    }
    my $largest = 0;
    for my $i ( 1 .. 3 ) { $largest = $i if $m[ 5 * $i ] > $m[ 5 * $largest ] }
    return _unit( 'mean', [ map { $v[ 4 * $_ + $largest ] } 0 .. 3 ], 4 );
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Rotation - Rotations by unit quaternions in pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(rotate); print join( ' ', @{ rotate( [ 1, 0, 0, 0 ], [ 1, 2, 3 ] ) } ), "\n";

=head1 DESCRIPTION

Rotations of 3-vectors by unit quaternions in the order w x y z. C<rotate> turns a vector. C<rotation_to_matrix> gives the row-major matrix. C<from_axis_angle> and C<from_rotation_vector> build a quaternion. C<angle_between> gives the shortest angle of two rotations. C<slerp> interpolates between them. Angles are in radians.

C<rotation_from_matrix>, C<to_axis_angle>, C<to_rotation_vector>, C<from_euler>, C<to_euler> and C<mean_rotation> complete the checked rotation conversions. See the main package POD for arguments, Euler orders and return values.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
