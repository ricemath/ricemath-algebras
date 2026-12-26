package Math::RiceMath::Algebras::Large;
use 5.020;
## no critic (ControlStructures::ProhibitDeepNests) -- The recursive fast product mirrors src/large.rs.
## no critic (NamingConventions::ProhibitAmbiguousNames) -- Short names follow the Rust source.
## no critic (Subroutines::ProhibitManyArgs) -- The recursive helper carries slices and flags.
use strict;
use warnings;
use Exporter                        qw(import);
use Math::RiceMath::Algebras::Error qw(invalid no_value);

our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(
    large_work_len mul_large mul_large_fast mul_large_direct
    conj_large norm_large large_fast_multiplication_count large_multiplication_count
);

my $MAX_LEVELS = 12;
my $DIRECT_MAX = 4;

sub _is_finite {
    my ($v) = @_;
    return defined $v && $v == $v && ( $v - $v ) == 0;
}

sub _check_gammas {
    my ($gammas) = @_;
    invalid( 'gammas', 'must hold 1 to 12 values (N from 2 to 4096)' )->throw
        if ref $gammas ne 'ARRAY' || @{$gammas} < 1 || @{$gammas} > $MAX_LEVELS;
    for my $g ( @{$gammas} ) {
        invalid( 'gammas', 'each gamma must be -1 or +1' )->throw
            if !defined $g || ( $g != 1 && $g != -1 );
    }
    return 1 << scalar @{$gammas};
}

sub _check_elem {
    my ( $name, $x, $n ) = @_;
    invalid( $name, 'the length must be 2^(number of gammas)' )->throw
        if ref $x ne 'ARRAY' || @{$x} != $n;
    for my $v ( @{$x} ) {
        invalid( $name, 'a coefficient is NaN or infinite' )->throw if !_is_finite($v);
    }
    return;
}

sub _wsign {
    my ( $gam, $j ) = @_;
    my $s = 1;
    for my $k ( 0 .. $#{$gam} ) {
        if ( ( $j >> $k ) & 1 ) {
            $s *= -$gam->[$k];
        }
    }
    return $s;
}

sub _bsign {
    my ( $gam, $i, $j ) = @_;
    my ( $x,   $y, $s ) = ( $i, $j, 1 );
    for ( my $k = scalar @{$gam}; $k >= 1; $k-- ) {
        my $h  = 1 << ( $k - 1 );
        my $xh = ( $x & $h ) != 0;
        my $yh = ( $y & $h ) != 0;
        $x &= $h - 1;
        $y &= $h - 1;
        if ( !$xh && $yh ) {
            ( $x, $y ) = ( $y, $x );
        }
        elsif ( $xh && !$yh ) {
            $s = -$s if $y != 0;
        }
        elsif ( $xh && $yh ) {
            $s *= $gam->[ $k - 1 ];
            $s = -$s if $y != 0;
            ( $x, $y ) = ( $y, $x );
        }
    }
    return $s;
}

sub _emul {
    my ( $comp, $x, $y ) = @_;
    return [ $x->[0] * $y->[0], 0 ] if !$comp;
    my ( $a, $b ) = @{$x};
    my ( $c, $d ) = @{$y};
    my $k1 = $c * ( $a + $b );
    my $k2 = $a * ( $d - $c );
    my $k3 = $b * ( $c + $d );
    return [ $k1 - $k3, $k1 + $k2 ];
}

sub _lift {
    my ( $src, $h, $r_i, $minus ) = @_;
    my @dst;
    for my $j ( 0 .. $h - 1 ) {
        my $u  = $src->[$j];
        my $s  = $j == 0 ? [ 0, 0 ] : $src->[ $h + $j ];
        my $rs = $r_i    ? [ -$s->[1], $s->[0] ] : $s;
        $dst[$j]
            = $minus
            ? [ $u->[0] - $rs->[0], $u->[1] - $rs->[1] ]
            : [ $u->[0] + $rs->[0], $u->[1] + $rs->[1] ];
    }
    return \@dst;
}

sub _crec {
    my ( $gam, $comp, $x, $y ) = @_;
    my $n   = scalar @{$gam};
    my $l   = 1 << $n;
    my $h   = $l >> 1;
    my @out = map { [ 0, 0 ] } 0 .. $l - 1;
    return \@out if $n < 2;
    my $m     = $gam->[-1];
    my @lower = @{$gam}[ 0 .. $n - 2 ];

    if ( $n >= 3 ) {
        my $r_i = $m == -1;
        if ( $comp || $m > 0 ) {
            my $pa = _lift( $x, $h, $r_i, 0 );
            my $qa = _lift( $y, $h, $r_i, 0 );
            my $fa = _crec( \@lower, $comp, $pa, $qa );
            my $pb = _lift( $x, $h, $r_i, 1 );
            my $qb = _lift( $y, $h, $r_i, 1 );
            my $fb = _crec( \@lower, $comp, $pb, $qb );
            for my $j ( 0 .. $h - 1 ) {
                my ( $a, $b ) = ( $fa->[$j], $fb->[$j] );
                my $dsum = [ ( $a->[0] + $b->[0] ) * 0.5, $comp ? ( $a->[1] + $b->[1] ) * 0.5 : 0 ];
                my $diff = [ ( $a->[0] - $b->[0] ) * 0.5, $comp ? ( $a->[1] - $b->[1] ) * 0.5 : 0 ];
                $out[$j] = $dsum;
                $out[ $h + $j ] = $r_i ? [ $diff->[1], -$diff->[0] ] : $diff;
            }
        }
        else {
            my $p = _lift( $x, $h, 1, 0 );
            my $q = _lift( $y, $h, 1, 0 );
            my $t = _crec( \@lower, 1, $p, $q );
            for my $j ( 0 .. $h - 1 ) {
                $out[$j] = [ $t->[$j][0], 0 ];
                $out[ $h + $j ] = [ $t->[$j][1], 0 ];
            }
        }
    }
    my ( $g, $d ) = ( $x->[$h], $y->[$h] );
    my @lam = ( 0, 0 );
    for my $j ( 1 .. $h - 1 ) {
        my ( $u, $v ) = ( $x->[$j], $y->[$j] );
        my ( $s, $t ) = ( $x->[ $h + $j ], $y->[ $h + $j ] );
        my $sv   = _emul( $comp, $s, $v );
        my $tu   = _emul( $comp, $t, $u );
        my @term = ( $sv->[0] - $tu->[0], $sv->[1] - $tu->[1] );
        if ( _wsign( \@lower, $j ) > 0 ) {
            $lam[0] += $term[0];
            $lam[1] += $term[1];
        }
        else {
            $lam[0] -= $term[0];
            $lam[1] -= $term[1];
        }
        my $ds1 = _emul( $comp, $d, $s );
        my $gt1 = _emul( $comp, $g, $t );
        my @ds  = ( $ds1->[0] - $gt1->[0], $ds1->[1] - $gt1->[1] );
        my $du1 = _emul( $comp, $d, $u );
        my $gv1 = _emul( $comp, $g, $v );
        my @du  = ( $du1->[0] - $gv1->[0], $du1->[1] - $gv1->[1] );
        if ( $m > 0 ) {
            $out[$j][0] += $ds[0];
            $out[$j][1] += $ds[1];
        }
        else {
            $out[$j][0] -= $ds[0];
            $out[$j][1] -= $ds[1];
        }
        $out[ $h + $j ][0] = $du[0] - $out[ $h + $j ][0];
        $out[ $h + $j ][1] = $du[1] - $out[ $h + $j ][1];
    }
    $out[$h][0] = $lam[0] - $out[$h][0];
    $out[$h][1] = $lam[1] - $out[$h][1];
    return \@out;
}

sub large_work_len {
    my ($n) = @_;
    return 0 if !defined $n || $n < 2 || $n > 4096 || ( $n & ( $n - 1 ) ) != 0;
    my $lv = 0;
    my $t  = $n;
    while ( $t > 1 ) { $t >>= 1; $lv++ }
    return 2 * $n if $lv < 3;
    my $total = 2 * $n + 6 * ( $n >> 1 );
    for my $k ( 3 .. $lv - 1 ) {
        $total += 4 * ( 1 << ( $k - 1 ) );
    }
    return $total;
}

sub mul_large_direct {
    my ( $gammas, $a, $b ) = @_;
    my $n = _check_gammas($gammas);
    _check_elem( 'a', $a, $n );
    _check_elem( 'b', $b, $n );
    my @out = (0) x $n;
    for my $i ( 0 .. $n - 1 ) {
        for my $j ( 0 .. $n - 1 ) {
            my $t = $a->[$i] * $b->[$j];
            $out[ $i ^ $j ] += _bsign( $gammas, $i, $j ) > 0 ? $t : -$t;
        }
    }
    for my $v (@out) {
        no_value('result is not finite')->throw if !_is_finite($v);
    }
    return \@out;
}

sub mul_large_fast {
    my ( $gammas, $a, $b ) = @_;
    my $n = _check_gammas($gammas);
    _check_elem( 'a', $a, $n );
    _check_elem( 'b', $b, $n );
    my ( $p, $q ) = ( $a->[0], $b->[0] );
    my @xw    = map { [ $_ == 0 ? 0 : $a->[$_], 0 ] } 0 .. $n - 1;
    my @yw    = map { [ $_ == 0 ? 0 : $b->[$_], 0 ] } 0 .. $n - 1;
    my $c     = _crec( $gammas, 0, \@xw, \@yw );
    my @out   = map { $_->[0] } @{$c};
    my $inner = 0;

    for my $j ( 1 .. $n - 1 ) {
        my $t = $a->[$j] * $b->[$j];
        $inner   += _wsign( $gammas, $j ) > 0 ? $t : -$t;
        $out[$j] += $p * $b->[$j] + $q * $a->[$j];
    }
    $out[0] = $p * $q - $inner;
    for my $v (@out) {
        no_value('result is not finite')->throw if !_is_finite($v);
    }
    return \@out;
}

sub mul_large {
    my ( $gammas, $a, $b ) = @_;
    my $n = _check_gammas($gammas);
    return mul_large_direct( $gammas, $a, $b ) if $n <= $DIRECT_MAX;
    return mul_large_fast( $gammas, $a, $b );
}

sub conj_large {
    my ( $gammas, $a ) = @_;
    my $n = _check_gammas($gammas);
    _check_elem( 'a', $a, $n );
    return [ map { $_ == 0 ? $a->[0] : -$a->[$_] } 0 .. $n - 1 ];
}

sub norm_large {
    my ( $gammas, $a ) = @_;
    my $n = _check_gammas($gammas);
    _check_elem( 'a', $a, $n );
    my $total = 0;
    for my $j ( 0 .. $n - 1 ) {
        my $t = $a->[$j] * $a->[$j];
        $total += _wsign( $gammas, $j ) > 0 ? $t : -$t;
    }
    no_value('result is not finite')->throw if !_is_finite($total);
    return $total;
}

sub _count_c {
    my ( $gam, $comp ) = @_;
    my $n = scalar @{$gam};
    return 0 if $n < 2;
    my $h   = 1 << ( $n - 1 );
    my $per = $comp ? 3 : 1;
    my $c   = 6 * ( $h - 1 ) * $per;
    if ( $n >= 3 ) {
        my @lower = @{$gam}[ 0 .. $n - 2 ];
        $c += ( $comp || $gam->[-1] > 0 ) ? 2 * _count_c( \@lower, $comp ) : _count_c( \@lower, 1 );
    }
    return $c;
}

sub large_fast_multiplication_count {
    my ($gammas) = @_;
    my $n = _check_gammas($gammas);
    return 1 + 3 * ( $n - 1 ) + _count_c( $gammas, 0 );
}

sub large_multiplication_count {
    my ($gammas) = @_;
    my $n = _check_gammas($gammas);
    return $n * $n if $n <= $DIRECT_MAX;
    return large_fast_multiplication_count($gammas);
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Large - Large-dimension Cayley-Dickson products (N = 2..4096)

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Large qw(mul_large); print join( q{ }, @{ mul_large( [ -1, -1 ], [ 1, 2, 3, 4 ], [ 5, 6, 7, 8 ] ) } ), "\n";

=head1 DESCRIPTION

Implements C<large_work_len>, C<mul_large>, C<mul_large_fast>, C<mul_large_direct>,
C<conj_large>, C<norm_large>, C<large_fast_multiplication_count>, and
C<large_multiplication_count> in pure Perl.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
