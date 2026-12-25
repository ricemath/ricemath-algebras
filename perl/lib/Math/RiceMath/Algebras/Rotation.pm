package Math::RiceMath::Algebras::Rotation;
use 5.020;
use strict;
use warnings;
use Exporter                        qw(import);
use Math::RiceMath::Algebras::Error qw(invalid no_value);
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(rotate rotation_to_matrix from_axis_angle from_rotation_vector angle_between slerp);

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

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Rotation - Rotations by unit quaternions in pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(rotate); print join( ' ', @{ rotate( [ 1, 0, 0, 0 ], [ 1, 2, 3 ] ) } ), "\n";

=head1 DESCRIPTION

Rotations of 3-vectors by unit quaternions in the order w x y z. C<rotate> turns a vector. C<rotation_to_matrix> gives the row-major matrix. C<from_axis_angle> and C<from_rotation_vector> build a quaternion. C<angle_between> gives the shortest angle of two rotations. C<slerp> interpolates between them. Angles are in radians.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
