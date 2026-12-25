package Math::RiceMath::Algebras::Integral;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
use strict;
use warnings;
use Exporter qw(import);
use POSIX    ();
use Math::BigInt;
use Math::BigRat;
use Math::RiceMath::Algebras::Error     qw(invalid no_value fit);
use Math::RiceMath::Algebras::Scalar    qw(scalar_type);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        qw(mul);
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(is_hurwitz is_integral_octonion hurwitz_mul hurwitz_norm
    integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each
    octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact
    octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left
    octonion_div_rem_right octonion_div_rem_left);

# Integral quaternions (the Hurwitz order) and integral octonions (the E8 lattice). A coordinate
# is stored doubled: 1/2 is 1. Every step is checked; an overflow of the 64-bit integer is a
# NoValue error. Citation: definitions; read: none; locator: missing.

my $I64 = scalar_type('i64');
my @LINES
    = ( 0b0000_1110, 0b0011_0010, 0b1100_0010, 0b0101_0100, 0b1010_0100, 0b1001_1000, 0b0110_1000 );
my $MAX_I64 = Math::BigInt->new('9223372036854775807');
my $MIN_I64 = Math::BigInt->new('-9223372036854775808');
my $MAX_U64 = Math::BigInt->new('18446744073709551615');

sub _coset {
    my ($c) = @_;
    return 0                    if $c == 0;
    return 0xFF                 if $c == 1;
    return $LINES[ $c - 2 ] | 1 if $c <= 8;
    return ( ~( $LINES[ $c - 9 ] | 1 ) ) & 0xFF;
}

sub _odd {
    my ($x) = @_;
    my $m = 0;
    for my $i ( 0 .. $#{$x} ) { $m |= 1 << $i if $x->[$i] % 2 }
    return $m;
}

sub _swap {
    my ( $x, $order ) = @_;
    my @y = @{$x};
    @y[ 0, $order ] = @y[ $order, 0 ];
    return \@y;
}

sub _order {
    my ($order) = @_;
    invalid( 'order', 'must be from 1 to 7' )->throw
        if !defined $order || $order !~ /\A[0-9]+\z/xms || $order < 1 || $order > 7;
    return;
}

sub _len {
    my ( $name, $x, $n ) = @_;
    invalid( $name, "must have $n entries" )->throw if ref $x ne 'ARRAY' || @{$x} != $n;
    return;
}

sub _in_s {
    my ($x) = @_;
    my $m = _odd($x);
    return ( grep { _coset($_) == $m } 0 .. 15 ) ? 1 : 0;
}

sub is_hurwitz {
    my ($x) = @_;
    _len( 'x', $x, 4 );
    my $m = _odd($x);
    return ( $m == 0 || $m == 0b1111 ) ? 1 : 0;
}

sub is_integral_octonion {
    my ( $order, $x ) = @_;
    _order($order);
    _len( 'x', $x, 8 );
    return _in_s( _swap( $x, $order ) );
}

sub _halve {
    my ($p) = @_;
    for my $v ( @{$p} ) {
        invalid( 'a', 'product is not integral' )->throw if $v % 2;
        $v = ( $v - ( $v % 2 ) ) / 2;
    }
    return $p;
}

sub _sum_squares {
    my ($a) = @_;
    my $s = 0;
    for my $v ( @{$a} ) { $s = $I64->add( $s, $I64->mul( $v, $v ) ) }
    return $s;
}

sub _quarter {
    my ($s) = @_;
    return 0 + Math::BigInt->new("$s")->bdiv(4)->bstr;
}

sub _prod {
    my ( $levels, $a, $b ) = @_;
    my @out = (0) x ( 1 << $levels );
    mul( Math::RiceMath::Algebras::Signature->standard($levels), $a, $b, \@out, $I64 );
    return \@out;
}

sub _sub {
    my ( $a, $b ) = @_;
    return [ map { $I64->sub_( $a->[$_], $b->[$_] ) } 0 .. $#{$a} ];
}

sub _need_hurwitz {
    my ($a) = @_;
    invalid( 'a', 'not a Hurwitz quaternion' )->throw if !is_hurwitz($a);
    return;
}

sub _need_octonion {
    my ( $order, $a ) = @_;
    invalid( 'a', 'not an integral octonion of this order' )->throw
        if !is_integral_octonion( $order, $a );
    return;
}

sub hurwitz_mul {
    my ( $a, $b ) = @_;
    _need_hurwitz($_) for $a, $b;
    return _halve( _prod( 2, $a, $b ) );
}

sub hurwitz_norm {
    my ($a) = @_;
    _need_hurwitz($a);
    return _quarter( _sum_squares($a) );
}

sub integral_octonion_mul {
    my ( $order, $a, $b ) = @_;
    _need_octonion( $order, $_ ) for $a, $b;
    return _halve( _prod( 3, $a, $b ) );
}

sub octonion_norm {
    my ( $order, $a ) = @_;
    _need_octonion( $order, $a );
    return _quarter( _sum_squares($a) );
}

sub _positive {
    my ($n) = @_;
    invalid( 'n', 'must be positive' )->throw
        if !defined $n || $n !~ /\A[0-9]+\z/xms || Math::BigInt->new("$n") == 0;
    return Math::BigInt->new("$n");
}

sub _divisors {
    my ($n) = @_;
    my @d;
    my $r = $n->copy->bsqrt;
    for ( my $k = Math::BigInt->new(1); $k <= $r; $k->binc ) {
        next if $n % $k != 0;
        push @d, $k->copy;
        my $q = $n / $k;
        push @d, $q if $q != $k;
    }
    return @d;
}

sub _u64 {
    my ($v) = @_;
    no_value('integer overflow')->throw if $v > $MAX_U64;
    return "$v";
}

sub hurwitz_count {
    my ($n) = @_;
    my $m   = _positive($n);
    my $s   = Math::BigInt->new(0);
    $s += $_ for grep { $_ % 2 == 1 } _divisors($m);
    return _u64( $s * 24 );
}

sub octonion_count {
    my ($n) = @_;
    my $m   = _positive($n);
    my $s   = Math::BigInt->new(0);
    $s += $_**3 for _divisors($m);
    return _u64( $s * 240 );
}

sub _target {
    my ($n) = @_;
    my $m = _positive($n);
    no_value('norm does not fit')->throw if $m > $MAX_I64->copy->bdiv(4);
    return 4 * $m;
}

sub _walk {
    my ( $x, $i, $rest, $visit ) = @_;
    if ( $i == @{$x} ) {
        $visit->($x) if $rest == 0;
        return;
    }
    for ( my $v = 0; $v * $v <= $rest; $v++ ) {
        for my $s ( $v, -$v ) {
            $x->[$i] = $s;
            _walk( $x, $i + 1, $rest - $v * $v, $visit );
            last if $v == 0;
        }
    }
    $x->[$i] = 0;
    return;
}

sub hurwitz_for_each {
    my ( $n, $f ) = @_;
    my $target = _target($n);
    _walk( [ (0) x 4 ], 0, _num($target), sub { $f->( [ @{ $_[0] } ] ) if is_hurwitz( $_[0] ) } );
    return;
}

sub octonion_for_each {
    my ( $order, $n, $f ) = @_;
    _order($order);
    my $target = _target($n);
    _walk( [ (0) x 8 ],
        0, _num($target), sub { $f->( [ @{ $_[0] } ] ) if _in_s( _swap( $_[0], $order ) ) } );
    return;
}

sub _unit_at {
    my ( $index, $limit, $each ) = @_;
    my ( $k, $found ) = ( 0, undef );
    $each->(
        sub {
            $found = $_[0] if $k == $index;
            $k++;
        }
    );
    invalid( 'index', "must be below $limit" )->throw if !defined $found || $index < 0;
    return $found;
}

sub hurwitz_unit {
    my ($index) = @_;
    return _unit_at( $index, 24, sub { hurwitz_for_each( 1, $_[0] ) } );
}

sub octonion_unit {
    my ( $order, $index ) = @_;
    _order($order);
    return _unit_at( $index, 240, sub { octonion_for_each( $order, 1, $_[0] ) } );
}

# $coord->($i, $odd) returns (m, distance) where distance is comparable by $less.
sub _nearest {
    my ( $n,     $masks, $ops ) = @_;
    my ( $coord, $add,   $less, $zero ) = @{$ops}{qw(coord add less zero)};
    my ( $best,  $best_dist );
    for my $mask ( @{$masks} ) {
        my $dist = $zero;
        my @cand;
        for my $i ( 0 .. $n - 1 ) {
            my $odd = ( $mask >> $i ) & 1;
            my ( $m, $d ) = $coord->( $i, $odd );
            $dist = $add->( $dist, $d );
            no_value('coordinate too large')->throw
                if $m > $MAX_I64->copy->bsub(1)->bdiv(2) || $m < $MIN_I64->copy->bdiv(2);
            push @cand, 2 * $m + $odd;
        }
        ( $best, $best_dist ) = ( \@cand, $dist ) if !defined $best || $less->( $dist, $best_dist );
    }
    return $best;
}

sub _float_nearest {
    my ( $p, $masks ) = @_;
    return _nearest(
        scalar @{$p},
        $masks,
        {   coord => sub {
                my ( $i, $odd ) = @_;
                my $t = $p->[$i] - ( $odd ? 0.5 : 0 );
                my $r = POSIX::floor( $t + 0.5 );
                no_value('coordinate too large')->throw if !( $r >= -4.0e18 && $r < 4.0e18 );
                my $d = $t - $r;
                return ( Math::BigInt->new( sprintf '%.0f', $r ), $d * $d );
            },
            add  => sub { $_[0] + $_[1] },
            less => sub { $_[0] < $_[1] },
            zero => 0,
        }
    );
}

sub _rat_nearest {
    my ( $p, $masks ) = @_;
    my $half = Math::BigRat->new('1/2');
    return _nearest(
        scalar @{$p},
        $masks,
        {   coord => sub {
                my ( $i, $odd ) = @_;
                my $t = $p->[$i]->copy;
                $t->bsub($half) if $odd;
                my $r = ( $t + $half )->bfloor->as_int;
                no_value('coordinate too large')->throw if $r > $MAX_I64 || $r < $MIN_I64;
                my $d = $t - Math::BigRat->new($r);
                return ( $r, $d * $d );
            },
            add  => sub { $_[0] + $_[1] },
            less => sub { $_[0] < $_[1] },
            zero => Math::BigRat->new(0),
        }
    );
}

sub _octonion_masks {
    return [ map { _coset($_) } 0 .. 15 ];
}

sub _finite {
    my ($p) = @_;
    for my $v ( @{$p} ) {
        invalid( 'p', 'must be finite' )->throw if !defined $v || ( $v - $v ) != 0;
    }
    return;
}

sub _rats {
    my ($p) = @_;
    return [ map { ref $_ && $_->isa('Math::BigRat') ? $_->copy : Math::BigRat->new("$_") } @{$p} ];
}

sub _num {
    my ($x) = @_;
    my $text = "$x";
    return $text + 0;
}

sub _plain {
    my ($list) = @_;
    return [ map { _num($_) } @{$list} ];
}

sub hurwitz_nearest {
    my ($p) = @_;
    _len( 'p', $p, 4 );
    _finite($p);
    return _plain( _float_nearest( $p, [ 0, 0b1111 ] ) );
}

sub hurwitz_nearest_exact {
    my ($p) = @_;
    _len( 'p', $p, 4 );
    return _plain( _rat_nearest( _rats($p), [ 0, 0b1111 ] ) );
}

sub octonion_nearest {
    my ( $order, $p ) = @_;
    _order($order);
    _len( 'p', $p, 8 );
    _finite($p);
    return _swap( _plain( _float_nearest( _swap( $p, $order ), _octonion_masks() ) ), $order );
}

sub octonion_nearest_exact {
    my ( $order, $p ) = @_;
    _order($order);
    _len( 'p', $p, 8 );
    return _swap( _plain( _rat_nearest( _swap( _rats($p), $order ), _octonion_masks() ) ), $order );
}

sub _conj {
    my ($a) = @_;
    my @c = @{$a};
    for my $i ( 1 .. $#c ) { $c[$i] = fit( $I64->checked_neg( $c[$i] ) ) }
    return \@c;
}

sub _den {
    my ($n) = @_;
    invalid( 'b', 'must not be zero' )->throw if $n == 0;
    return $I64->mul( $n, 4 );
}

sub _div_rem {
    my ( $levels, $order, $a, $b, $from_left ) = @_;
    my $oct = $levels == 3;
    my $nb  = $oct ? octonion_norm( $order, $b ) : hurwitz_norm($b);
    my $den = _den($nb);
    $oct ? octonion_norm( $order, $a ) : hurwitz_norm($a);
    my $cb  = _conj($b);
    my $t   = $from_left ? _prod( $levels, $cb, $a ) : _prod( $levels, $a, $cb );
    my @pts = map { Math::BigRat->new( Math::BigInt->new("$_"), Math::BigInt->new("$den") ) } @{$t};
    my $q;

    if ($oct) {
        $q = _swap( _plain( _rat_nearest( _swap( \@pts, $order ), _octonion_masks() ) ), $order );
    }
    else { $q = _plain( _rat_nearest( \@pts, [ 0, 0b1111 ] ) ) }
    my $prod;
    if ($oct) {
        $prod
            = $from_left
            ? integral_octonion_mul( $order, $b, $q )
            : integral_octonion_mul( $order, $q, $b );
    }
    else { $prod = $from_left ? hurwitz_mul( $b, $q ) : hurwitz_mul( $q, $b ) }
    return ( $q, _sub( $a, $prod ) );
}

sub hurwitz_div_rem_right  { my ( $a, $b )     = @_; return _div_rem( 2, 1, $a, $b, 0 ) }
sub hurwitz_div_rem_left   { my ( $a, $b )     = @_; return _div_rem( 2, 1, $a, $b, 1 ) }
sub octonion_div_rem_right { my ( $o, $a, $b ) = @_; return _div_rem( 3, $o, $a, $b, 0 ) }
sub octonion_div_rem_left  { my ( $o, $a, $b ) = @_; return _div_rem( 3, $o, $a, $b, 1 ) }

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Integral - integral quaternions and octonions

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Integral qw(octonion_div_rem_right);
    my ( $q, $r ) = octonion_div_rem_right( 1, [ 14, 2, 0, 0, 0, 0, 0, 0 ], [ 4, 2, 0, 0, 0, 2, 0, 0 ] );

=head1 DESCRIPTION

Doubled coordinates: the value 1/2 is stored as 1. Each function throws C<InvalidInput> or
C<NoValue>; an overflow of the 64-bit integer is C<NoValue>. See L<Math::RiceMath::Algebras>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
