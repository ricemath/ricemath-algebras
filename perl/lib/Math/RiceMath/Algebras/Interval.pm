package Math::RiceMath::Algebras::Interval;
use 5.020;
## no critic (Subroutines::RequireArgUnpacking) -- Short wrappers pass @_ straight through.
## no critic (Subroutines::ProtectPrivateSubs) -- Reuse the port's checked input validation.
## no critic (ControlStructures::ProhibitCascadingIfElse) -- Flat dispatch on the operation name.
use strict;
use warnings;
use Exporter                             qw(import);
use Math::RiceMath::Algebras::Error      qw(invalid no_value);
use Math::RiceMath::Algebras::Cd         ();
use Math::RiceMath::Algebras::Expression ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(interval interval_point mul_interval conj_interval norm_interval
    inverse_interval associator_interval evaluate_interval product_all_orders_interval
    is_zero_interval);

# An interval is a blessed [lo, hi] of finite doubles. Each operation rounds outward: an end
# that is not shown exact moves by max(|x| eps, min_positive eps), one step at most.
my $EPS   = 2**-52;
my $MINP  = 2.2250738585072014e-308;
my $FLOOR = $MINP / ( $EPS * $EPS );

sub _fin { my ($x) = @_; return ( $x - $x ) == 0 }

sub _finite {
    my ($x) = @_;
    no_value('the result overflows')->throw if !_fin($x);
    return $x;
}

sub _zero { return abs( $_[0] ) <= 0 }

sub _iv { my ( $lo, $hi ) = @_; return bless [ $lo, $hi ], __PACKAGE__ }

sub interval {
    my ( $lo, $hi ) = @_;
    invalid( 'lo', 'an end is not finite' )->throw
        if !defined $lo || !defined $hi || !_fin($lo) || !_fin($hi);
    invalid( 'lo', 'the lower end is above the upper end' )->throw if $lo > $hi;
    return _iv( 0.0 + $lo, 0.0 + $hi );
}

sub interval_point {
    my ($x) = @_;
    invalid( 'x', 'the value is not finite' )->throw if !defined $x || !_fin($x);
    return _iv( 0.0 + $x, 0.0 + $x );
}
sub lo       { return $_[0][0] }
sub hi       { return $_[0][1] }
sub width    { return $_[0][1] - $_[0][0] }
sub contains { return $_[0][0] <= $_[1] && $_[1] <= $_[0][1] ? 1 : 0 }

sub _pair {
    my ( $v, $exact ) = @_;
    _finite($v);
    return ( $v, $v ) if $exact;
    my $tiny = $MINP * $EPS;
    my $d    = abs($v) * $EPS;
    $d = $tiny if !( $d > $tiny );
    return ( _finite( $v - $d ), _finite( $v + $d ) );
}

sub _add_pair {
    my ( $a, $b ) = @_;
    my $s   = $a + $b;
    my $bb  = $s - $a;
    my $err = ( $a - ( $s - $bb ) ) + ( $b - $bb );
    return _pair( $s, _zero($err) );
}

sub _split {
    my ($a) = @_;
    my $c   = ( 2**27 + 1 ) * $a;
    my $hi  = $c - ( $c - $a );
    return ( $hi, $a - $hi );
}

sub _mul_flag {
    my ( $a, $b ) = @_;
    my $p = $a * $b;
    return ( $p, 1 ) if _zero($a) || _zero($b);
    return ( $p, 0 ) if !_fin($p) || abs($p) < $FLOOR;
    my ( $ah, $al ) = _split($a);
    my ( $bh, $bl ) = _split($b);
    my $err = ( ( $ah * $bh - $p ) + $ah * $bl + $al * $bh ) + $al * $bl;
    return ( $p, _fin($err) && _zero($err) ? 1 : 0 );
}

sub _mul_pair { my ( $p, $ex ) = _mul_flag(@_); return _pair( $p, $ex ) }

sub _div_pair {
    my ( $a, $b ) = @_;
    my $q = _finite( $a / $b );
    return ( $q, $q ) if _zero($a);
    my ( $p, $ex ) = _mul_flag( $q, $b );
    return _pair( $q, $ex && _zero( $p - $a ) );
}

sub _lu {
    my ( $lo, $hi ) = ( $_[0][0], $_[0][1] );
    for my $c (@_) {
        $lo = $c->[0] if $c->[0] < $lo;
        $hi = $c->[1] if $c->[1] > $hi;
    }
    return _iv( $lo, $hi );
}

sub _neg { return _iv( -$_[0][1], -$_[0][0] ) }

sub _add {
    return _iv( ( _add_pair( $_[0][0], $_[1][0] ) )[0], ( _add_pair( $_[0][1], $_[1][1] ) )[1] );
}
sub _sub { return _add( $_[0], _neg( $_[1] ) ) }

sub _mul {
    my ( $x, $y ) = @_;
    return _lu(
        [ _mul_pair( $x->[0], $y->[0] ) ],
        [ _mul_pair( $x->[0], $y->[1] ) ],
        [ _mul_pair( $x->[1], $y->[0] ) ],
        [ _mul_pair( $x->[1], $y->[1] ) ]
    );
}

sub _sqr {
    my ($x) = @_;
    my ( $a, $b ) = ( [ _mul_pair( $x->[0], $x->[0] ) ], [ _mul_pair( $x->[1], $x->[1] ) ] );
    return _iv( $a->[0], $b->[1] ) if $x->[0] >= 0;
    return _iv( $b->[0], $a->[1] ) if $x->[1] <= 0;
    return _iv( 0.0,     $a->[1] > $b->[1] ? $a->[1] : $b->[1] );
}

sub _holds_zero { return $_[0][0] <= 0 && $_[0][1] >= 0 }

sub _div {
    my ( $x, $y ) = @_;
    no_value('the divisor interval holds 0')->throw if _holds_zero($y);
    return _lu(
        [ _div_pair( $x->[0], $y->[0] ) ],
        [ _div_pair( $x->[0], $y->[1] ) ],
        [ _div_pair( $x->[1], $y->[0] ) ],
        [ _div_pair( $x->[1], $y->[1] ) ]
    );
}

sub _hull {
    return _iv( $_[1][0] < $_[0][0] ? $_[1][0] : $_[0][0],
        $_[1][1] > $_[0][1] ? $_[1][1] : $_[0][1] );
}

sub _check {
    my ( $sig, $name, $x ) = @_;
    invalid( $name, 'length is not the dimension of the signature' )->throw
        if ref $x ne 'ARRAY' || @{$x} != $sig->dim;
    for my $v ( @{$x} ) {
        invalid( $name, 'a coefficient is not an interval' )->throw
            if !ref $v || !$v->isa(__PACKAGE__);
    }
    return;
}

sub _mul_core {
    my ( $sig, $a, $b ) = @_;
    my @acc = map { _iv( 0.0, 0.0 ) } 1 .. $sig->dim;
    for my $i ( 0 .. $#{$a} ) {
        for my $j ( 0 .. $#{$b} ) {
            my $s = Math::RiceMath::Algebras::Cd::_sign( $sig, $i, $j );
            next if !$s;
            my $p = _mul( $a->[$i], $b->[$j] );
            $acc[ $i ^ $j ] = $s > 0 ? _add( $acc[ $i ^ $j ], $p ) : _sub( $acc[ $i ^ $j ], $p );
        }
    }
    return \@acc;
}

sub _put {
    my ( $sig, $out, $r ) = @_;
    invalid( 'out', 'must hold at least the dimension of the signature' )->throw
        if ref $out ne 'ARRAY' || @{$out} < $sig->dim;
    @{$out}[ 0 .. $#{$r} ] = @{$r};
    return;
}

sub mul_interval {
    my ( $sig, $a, $b, $out ) = @_;
    _check( $sig, 'a', $a );
    _check( $sig, 'b', $b );
    _put( $sig, $out, _mul_core( $sig, $a, $b ) );
    return;
}

sub _conj {
    my ($a) = @_;
    return [ map { $_ ? _neg( $a->[$_] ) : $a->[$_] } 0 .. $#{$a} ];
}

sub conj_interval {
    my ( $sig, $a, $out ) = @_;
    _check( $sig, 'a', $a );
    _put( $sig, $out, _conj($a) );
    return;
}

sub _norm {
    my ( $sig, $a ) = @_;
    my $acc = _iv( 0.0, 0.0 );
    for my $i ( 0 .. $#{$a} ) {
        my $w = $sig->weight($i);
        next if !$w;
        my $sq = _sqr( $a->[$i] );
        $acc = $w > 0 ? _add( $acc, $sq ) : _sub( $acc, $sq );
    }
    return $acc;
}

sub norm_interval {
    my ( $sig, $a ) = @_;
    _check( $sig, 'a', $a );
    return _norm( $sig, $a );
}

sub _inverse {
    my ( $sig, $a ) = @_;
    my $n = _norm( $sig, $a );
    no_value('the norm interval holds 0')->throw if _holds_zero($n);
    return [ map { _div( $_, $n ) } @{ _conj($a) } ];
}

sub inverse_interval {
    my ( $sig, $a, $out ) = @_;
    _check( $sig, 'a', $a );
    _put( $sig, $out, _inverse( $sig, $a ) );
    return;
}

sub associator_interval {
    my ( $sig, $a, $b, $c, $out ) = @_;
    _check( $sig, $_->[0], $_->[1] ) for [ a => $a ], [ b => $b ], [ c => $c ];
    my $l = _mul_core( $sig, _mul_core( $sig, $a, $b ), $c );
    my $r = _mul_core( $sig, $a, _mul_core( $sig, $b, $c ) );
    _put( $sig, $out, [ map { _sub( $l->[$_], $r->[$_] ) } 0 .. $#{$l} ] );
    return;
}

sub evaluate_interval {
    my ( $sig, $steps, $inputs, $out ) = @_;
    invalid( 'inputs', 'must be an array of elements' )->throw if ref $inputs ne 'ARRAY';
    Math::RiceMath::Algebras::Expression::expression_check( $steps, scalar @{$inputs} );
    _check( $sig, 'inputs', $_ ) for @{$inputs};
    my @st;
    for my $s ( @{$steps} ) {
        if    ( $s =~ /\Ax([0-9]+)\z/xms ) { push @st, [ @{ $inputs->[$1] } ] }
        elsif ( $s eq 'mul' ) {
            my $b = pop @st;
            my $a = pop @st;
            push @st, _mul_core( $sig, $a, $b );
        }
        elsif ( $s eq 'add' || $s eq 'sub' ) {
            my $b = pop @st;
            my $a = pop @st;
            push @st,
                [ map { $s eq 'add' ? _add( $a->[$_], $b->[$_] ) : _sub( $a->[$_], $b->[$_] ) }
                    0 .. $#{$a} ];
        }
        elsif ( $s eq 'neg' ) {
            push @st, [ map { _neg($_) } @{ pop @st } ];
        }
        elsif ( $s eq 'conj' ) { push @st, _conj( pop @st ) }
        else                   { push @st, _inverse( $sig, pop @st ) }
    }
    _put( $sig, $out, $st[0] );
    return;
}

# One bound for every bracketing of the product of the factors, in the given order.
sub product_all_orders_interval {
    my ( $sig, $factors, $out ) = @_;
    invalid( 'factors', 'at least one factor is needed' )->throw
        if ref $factors ne 'ARRAY' || !@{$factors};
    _check( $sig, 'factors', $_ ) for @{$factors};
    my $n = @{$factors};
    my @w;
    $w[$_][$_] = [ @{ $factors->[$_] } ] for 0 .. $n - 1;
    for my $len ( 2 .. $n ) {
        for my $i ( 0 .. $n - $len ) {
            my $j = $i + $len - 1;
            my $best;
            for my $k ( $i .. $j - 1 ) {
                my $p = _mul_core( $sig, $w[$i][$k], $w[ $k + 1 ][$j] );
                $best = $best ? [ map { _hull( $best->[$_], $p->[$_] ) } 0 .. $#{$p} ] : $p;
            }
            $w[$i][$j] = $best;
        }
    }
    _put( $sig, $out, $w[0][ $n - 1 ] );
    return;
}

# Returns 'zero', 'non_zero' or 'unknown'.
sub is_zero_interval {
    my ( $sig, $a ) = @_;
    _check( $sig, 'a', $a );
    my $all = 1;
    for my $v ( @{$a} ) {
        return 'non_zero' if !_holds_zero($v);
        $all = 0          if !( _zero( $v->[0] ) && _zero( $v->[1] ) );
    }
    return $all ? 'zero' : 'unknown';
}
1;
__END__

=head1 NAME

Math::RiceMath::Algebras::Interval - guaranteed interval bounds

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(Signature);
    use Math::RiceMath::Algebras::Interval qw(interval mul_interval);
    my @x = map { interval( $_, $_ ) } 1, 2;
    my @out = (undef) x 2;
    mul_interval( Signature()->COMPLEX, \@x, \@x, \@out );

=head1 DESCRIPTION

C<interval($lo,$hi)> and C<interval_point($x)> make an interval of finite doubles; the methods C<lo>, C<hi>, C<width> and C<contains($x)> read it. Each operation rounds outward: the result holds every value that the exact operation gives for exact values inside the inputs. An end moves one step (at least one and at most two units in the last place) unless the operation is shown exact, so small integers give intervals of width 0. Only doubles (f64) are supported. C<mul_interval($sig,\@a,\@b,\@out)>, C<conj_interval>, C<norm_interval($sig,\@a)> (an interval, the weighted sum of squares), C<inverse_interval> and C<associator_interval($sig,\@a,\@b,\@c,\@out)> work on elements of intervals. C<evaluate_interval($sig,\@steps,\@inputs,\@out)> bounds an expression (see L<Math::RiceMath::Algebras::Expression>) for the brackets it has; the bound does not hold for another bracketing. C<product_all_orders_interval($sig,\@factors,\@out)> gives one bound for every bracketing of the product of the factors in the given order, with the hull of each run: it is safe but can be wider than the true spread. C<is_zero_interval($sig,\@a)> answers C<zero>, C<non_zero> or C<unknown>. A division by an interval that holds 0, a norm interval that holds 0 or an overflow throws C<NoValue>. A bound holds with certainty; it is not a standard uncertainty.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
