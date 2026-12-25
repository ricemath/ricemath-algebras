package Math::RiceMath::Algebras::ZeroDivisors;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
## no critic (ControlStructures::ProhibitDeepNests) -- The elimination loops follow the algorithm.
## no critic (NamingConventions::ProhibitAmbiguousNames) -- Short names follow the Rust source.
## no critic (Subroutines::ProhibitManyArgs) -- The two-term test has seven indices.
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
use strict;
use warnings;
use Exporter                            qw(import);
use Math::BigInt                        ();
use Math::RiceMath::Algebras::Error     qw(invalid no_value);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        qw(basis_product);
use Math::RiceMath::Algebras::Sedenion  qw(is_zero_divisor_float annihilator_float);
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(is_zero_divisor_in annihilator_in is_zero_divisor_float_in
    annihilator_float_in two_term_zero_divisor_count two_term_zero_divisor_planes
    annihilator_angles zero_divisor_from_octonions zero_divisor_work_len);

my $MAX = Math::BigInt->new('9223372036854775807');
my $MIN = Math::BigInt->new('-9223372036854775808');

sub zero_divisor_work_len { my ($levels) = @_; return 1 << ( 2 * $levels ) }

sub _fit {
    my ($v) = @_;
    no_value('an intermediate value does not fit i64')->throw if $v > $MAX || $v < $MIN;
    return $v;
}

sub _check {
    my ( $sig, $side, $v, $exact ) = @_;
    invalid( 'side', 'must be left or right' )->throw
        if !defined $side || $side !~ /\A(?:left|right)\z/xms;
    invalid( 'v', 'the length must be the dimension of the signature' )->throw
        if ref $v ne 'ARRAY' || @{$v} != $sig->dim;
    for my $x ( @{$v} ) {
        invalid( 'v',
            $exact ? 'a coefficient is not an i64 integer' : 'a coefficient is NaN or infinite' )
            ->throw
            if !defined $x
            || ( $exact ? "$x" !~ /\A-?[0-9]+\z/xms : ( $x != $x || ( $x - $x ) != 0 ) );
    }
    return;
}

sub _matrix {
    my ( $sig, $side, $v, $exact ) = @_;
    my $n = $sig->dim;
    return [
        map {
            my $k = $_;
            [   map {
                    my $j = $_;
                    my $i = $k ^ $j;
                    my $s
                        = $side eq 'left'
                        ? basis_product( $sig, $i, $j )->[0]
                        : basis_product( $sig, $j, $i )->[0];
                    my $x = $exact ? Math::BigInt->new("$v->[$i]") : 0.0 + $v->[$i];
                    $s < 0 ? -$x : $x
                } 0 .. $n - 1
            ]
        } 0 .. $n - 1
    ];
}

# Fraction-free Gauss-Jordan elimination (Bareiss); every division is exact.
sub _eliminate {
    my ($m)  = @_;
    my $n    = @{$m};
    my $prev = Math::BigInt->new(1);
    my ( $rank, @pivots ) = (0);
    for my $col ( 0 .. $n - 1 ) {
        my ($p) = grep { !$m->[$_][$col]->is_zero } $rank .. $n - 1;
        next if !defined $p;
        @{$m}[ $p, $rank ] = @{$m}[ $rank, $p ];
        my $piv = $m->[$rank][$col];
        for my $i ( grep { $_ != $rank } 0 .. $n - 1 ) {
            my $a = $m->[$i][$col];
            for my $j ( 0 .. $n - 1 ) {
                my $d = _fit( _fit( $piv * $m->[$i][$j] ) - _fit( $a * $m->[$rank][$j] ) );
                $m->[$i][$j] = $d / $prev;
            }
        }
        push @pivots, $col;
        $prev = $piv;
        $rank++;
    }
    return ( $rank, $prev, \@pivots );
}

sub is_zero_divisor_in {
    my ( $sig, $side, $v ) = @_;
    _check( $sig, $side, $v, 1 );
    return 0 if !grep { $_ != 0 } @{$v};
    my ($rank) = _eliminate( _matrix( $sig, $side, $v, 1 ) );
    return $rank < $sig->dim ? 1 : 0;
}

sub annihilator_in {
    my ( $sig, $side, $v, $out ) = @_;
    _check( $sig, $side, $v, 1 );
    my $m = _matrix( $sig, $side, $v, 1 );
    my ( $rank, $d, $pivots ) = _eliminate($m);
    my %is_pivot = map { $_ => 1 } @{$pivots};
    my @basis;
    for my $f ( grep { !$is_pivot{$_} } 0 .. $sig->dim - 1 ) {
        my @w = ( Math::BigInt->new(0) ) x $sig->dim;
        $w[$f] = $d->copy;
        $w[ $pivots->[$_] ] = _fit( -$m->[$_][$f] ) for 0 .. $rank - 1;
        push @basis, [ map { $_->numify } @w ];
    }
    invalid( 'out', 'the output has too few slots for the kernel basis' )->throw
        if ref $out ne 'ARRAY' || @{$out} < @basis;
    @{$out}[ 0 .. $#basis ] = @basis;
    return scalar @basis;
}

sub _tol {
    my ($m) = @_;
    my $big = 0.0;
    for my $x ( map { @{$_} } @{$m} ) {
        $big = abs $x if abs $x > $big;
    }
    return $big * 2**-52 * 16 * @{$m};
}

sub _eliminate_float {
    my ($m) = @_;
    my $n   = @{$m};
    my $tol = _tol($m);
    my ( $rank, @pivots, $rejected ) = (0);
    my $smallest = 1.7976931348623157e308;
    $rejected = 0.0;
    for my $col ( 0 .. $n - 1 ) {
        my ( $best, $mag ) = ( $rank, 0.0 );
        for my $r ( $rank .. $n - 1 ) {
            ( $best, $mag ) = ( $r, abs $m->[$r][$col] ) if abs $m->[$r][$col] > $mag;
        }
        if ( $mag <= $tol ) { $rejected = $mag if $mag > $rejected; next }
        @{$m}[ $best, $rank ] = @{$m}[ $rank, $best ];
        my $p = $m->[$rank][$col];
        $m->[$rank][$_] /= $p for 0 .. $n - 1;
        for my $i ( grep { $_ != $rank } 0 .. $n - 1 ) {
            my $a = $m->[$i][$col];
            $m->[$i][$_] -= $a * $m->[$rank][$_] for 0 .. $n - 1;
        }
        $smallest = $mag if $mag < $smallest;
        push @pivots, $col;
        $rank++;
    }
    return ( $rank, $smallest, $rejected, \@pivots, $tol );
}

sub is_zero_divisor_float_in {
    my ( $sig, $side, $v ) = @_;
    _check( $sig, $side, $v, 0 );
    return 'no' if !grep { $_ != 0 } @{$v};
    my $m = _matrix( $sig, $side, $v, 0 );
    my ( $rank, $smallest, $rejected, undef, $tol ) = _eliminate_float($m);
    my $n = $sig->dim;
    return $rank == $n
        ? ( $smallest > $tol * 1024      ? 'no'  : 'unknown' )
        : ( $rejected * 1024 < $smallest ? 'yes' : 'unknown' );
}

sub annihilator_float_in {
    my ( $sig, $side, $v, $out ) = @_;
    _check( $sig, $side, $v, 0 );
    my $m = _matrix( $sig, $side, $v, 0 );
    my ( $rank, undef, undef, $pivots ) = _eliminate_float($m);
    my %is_pivot = map { $_ => 1 } @{$pivots};
    my @basis;
    for my $f ( grep { !$is_pivot{$_} } 0 .. $sig->dim - 1 ) {
        my @w = (0.0) x $sig->dim;
        $w[$f] = 1.0;
        $w[ $pivots->[$_] ] = -$m->[$_][$f] for 0 .. $rank - 1;
        push @basis, \@w;
    }
    _orthonormalize( \@basis );
    invalid( 'out', 'the output has too few slots for the kernel basis' )->throw
        if ref $out ne 'ARRAY' || @{$out} < @basis;
    @{$out}[ 0 .. $#basis ] = @basis;
    return scalar @basis;
}

sub _orthonormalize {
    my ($basis) = @_;
    for my $a ( 0 .. $#{$basis} ) {
        my $w = $basis->[$a];
        for ( 1 .. 2 ) {
            for my $b ( 0 .. $a - 1 ) {
                my $dot = 0.0;
                $dot += $w->[$_] * $basis->[$b][$_] for 0 .. $#{$w};
                $w->[$_] -= $dot * $basis->[$b][$_] for 0 .. $#{$w};
            }
        }
        my $s = 0.0;
        $s += $_ * $_ for @{$w};
        no_value('the annihilator basis is degenerate')->throw if !$s;
        $_ /= sqrt $s for @{$w};
    }
    return;
}

sub _vanishes {
    my ( $sig, $i, $j, $s, $k, $l, $t ) = @_;
    my @terms = (
        [ $i ^ $k, basis_product( $sig, $i, $k )->[0] ],
        [ $i ^ $l, $t * basis_product( $sig, $i, $l )->[0] ],
        [ $j ^ $k, $s * basis_product( $sig, $j, $k )->[0] ],
        [ $j ^ $l, $s * $t * basis_product( $sig, $j, $l )->[0] ],
    );
    for my $x (@terms) {
        my $sum = 0;
        $sum += $_->[1] for grep { $_->[0] == $x->[0] } @terms;
        return 0 if $sum;
    }
    return 1;
}

my %MARKS;

sub _marks {
    my ($levels) = @_;
    invalid( 'levels', 'levels is 1 to 6' )->throw if !defined $levels || $levels !~ /\A[1-6]\z/xms;
    return $MARKS{$levels} //= _enumerate($levels);
}

sub _enumerate {
    my ($levels) = @_;
    my $sig      = Math::RiceMath::Algebras::Signature->standard($levels);
    my $n        = $sig->dim;
    my %flags;
    for my $i ( 0 .. $n - 1 ) {
        for my $j ( $i + 1 .. $n - 1 ) {
            for my $bit ( 0, 1 ) {
                my $s     = $bit ? -1 : 1;
                my $found = 0;
            SEARCH:
                for my $k ( 0 .. $n - 1 ) {
                    for my $l ( $k + 1 .. $n - 1 ) {
                        for my $t ( 1, -1 ) {
                            next if $k == $i && $l == $j && $t == $s;
                            if ( _vanishes( $sig, $i, $j, $s, $k, $l, $t ) ) {
                                $found = 1;
                                last SEARCH;
                            }
                        }
                    }
                }
                $flags{"$i,$j"} |= 1 << $bit if $found;
            }
        }
    }
    return \%flags;
}

sub two_term_zero_divisor_count {
    my ($levels) = @_;
    my $flags    = _marks($levels);
    my $elements = 0;
    $elements += ( $_ & 1 ) + ( $_ >> 1 ) for values %{$flags};
    return ( $elements, scalar keys %{$flags} );
}

sub two_term_zero_divisor_planes {
    my ( $levels, $out ) = @_;
    my $flags  = _marks($levels);
    my @planes = map { [ split /,/xms ] } keys %{$flags};
    @planes = sort { $a->[0] <=> $b->[0] || $a->[1] <=> $b->[1] } @planes;
    if ( ref $out eq 'ARRAY' ) {
        my $last = ( @planes < @{$out} ? scalar @planes : scalar @{$out} ) - 1;
        @{$out}[ 0 .. $last ] = @planes[ 0 .. $last ];
    }
    return scalar @planes;
}

sub zero_divisor_from_octonions {
    my ( $a, $b ) = @_;
    invalid( 'a', '7 + 7 coefficients are needed' )->throw
        if ref $a ne 'ARRAY' || ref $b ne 'ARRAY' || @{$a} != 7 || @{$b} != 7;
    for my $x ( @{$a}, @{$b} ) {
        invalid( 'a', 'finite coefficients are needed' )->throw if !defined $x || ( $x - $x ) != 0;
    }
    my $dot
        = sub { my ( $p, $q ) = @_; my $s = 0.0; $s += $p->[$_] * $q->[$_] for 0 .. 6; return $s };
    my $tol = 2**-52 * 1024;
    invalid( 'a', 'a and b must be orthonormal' )->throw
        if abs( $dot->( $a, $a ) - 1 ) > $tol
        || abs( $dot->( $b, $b ) - 1 ) > $tol
        || abs $dot->( $a, $b ) > $tol;
    return [ 0.0, @{$a}, 0.0, @{$b} ];
}

sub _angle_basis {
    my ($v) = @_;
    my $test = is_zero_divisor_float($v);
    invalid( 'v', 'the input is not a zero divisor' )->throw if !$test;
    my @basis = (undef) x 16;
    my $n     = annihilator_float( $v, \@basis );
    $#basis = $n - 1;
    no_value('the test cannot decide that the input is a zero divisor')->throw if $n != 4;
    _orthonormalize( \@basis );
    return \@basis;
}

sub annihilator_angles {
    my ( $v,  $u )  = @_;
    my ( $ba, $bb ) = ( _angle_basis($v), _angle_basis($u) );
    my @cols;
    for my $j ( 0 .. 3 ) {
        my @col;
        for my $i ( 0 .. 3 ) {
            my $m = 0.0;
            $m += $ba->[$i][$_] * $bb->[$j][$_] for 0 .. 15;
            $col[$i] = $m;
        }
        for my $k ( 0 .. 15 ) {
            my $r = $bb->[$j][$k];
            $r -= $col[$_] * $ba->[$_][$k] for 0 .. 3;
            $col[ 4 + $k ] = $r;
        }
        push @cols, \@col;
    }
    my $eps  = 2**-52;
    my $done = 0;
    for ( 1 .. 60 ) {
        $done = 1;
        for my $p ( 0 .. 3 ) {
            for my $q ( $p + 1 .. 3 ) {
                my ( $alpha, $beta, $gamma ) = ( 0.0, 0.0, 0.0 );
                for my $k ( 0 .. 3 ) {
                    $alpha += $cols[$p][$k]**2;
                    $beta  += $cols[$q][$k]**2;
                    $gamma += $cols[$p][$k] * $cols[$q][$k];
                }
                next
                    if $gamma == 0
                    || abs($gamma) <= $eps * sqrt( $alpha * $beta )
                    || ( $alpha <= $eps * $eps && $beta <= $eps * $eps );
                $done = 0;
                my $zeta = ( $beta - $alpha ) / ( 2 * $gamma );
                my $t    = ( $zeta < 0 ? -1 : 1 ) / ( abs($zeta) + sqrt( 1 + $zeta * $zeta ) );
                my $c    = 1 / sqrt( 1 + $t * $t );
                my $s    = $c * $t;
                for my $k ( 0 .. 19 ) {
                    my ( $x, $y ) = ( $cols[$p][$k], $cols[$q][$k] );
                    $cols[$p][$k] = $c * $x - $s * $y;
                    $cols[$q][$k] = $s * $x + $c * $y;
                }
            }
        }
        last if $done;
    }
    no_value('the Jacobi sweeps did not converge')->throw if !$done;
    my @found = map {
        my $col = $_;
        my ( $sn, $cs ) = ( 0.0, 0.0 );
        $sn += $col->[$_]**2 for 4 .. 19;
        $cs += $col->[$_]**2 for 0 .. 3;
        atan2 sqrt($sn), sqrt($cs)
    } @cols;
    return [ sort { $a <=> $b } @found ];
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::ZeroDivisors - zero divisors of every dimension up to 64

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(two_term_zero_divisor_count);
    my ( $elements, $planes ) = two_term_zero_divisor_count(5);
    print "$elements $planes\n";

=head1 DESCRIPTION

C<is_zero_divisor_in> and C<annihilator_in> are exact on i64 integers; C<is_zero_divisor_float_in> and C<annihilator_float_in> use doubles. C<$side> is C<left> or C<right>. C<two_term_zero_divisor_count> and C<two_term_zero_divisor_planes> enumerate the two-term zero divisors. C<annihilator_angles> gives the four principal angles in radians between the annihilators of two sedenion zero divisors. C<zero_divisor_from_octonions> builds a sedenion zero divisor from two orthonormal imaginary octonions.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
