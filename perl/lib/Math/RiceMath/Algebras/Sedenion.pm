package Math::RiceMath::Algebras::Sedenion;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
use strict;
use warnings;
use Exporter                            qw(import);
use Math::BigInt                        ();
use Math::BigRat                        ();
use Math::RiceMath::Algebras::Error     qw(invalid no_value);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        qw(basis_product);
use Math::RiceMath::Algebras::Big       qw(big_ratio_from_f64 big_ratio_to_f64);
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(zero_divisor_quartic left_determinant is_zero_divisor is_zero_divisor_float
    annihilator annihilator_float zero_divisor_planes);

my $MAX = Math::BigInt->new('9223372036854775807');
my $MIN = Math::BigInt->new('-9223372036854775808');

sub _fit {
    my ($v) = @_;
    no_value('an intermediate value does not fit i64')->throw if $v > $MAX || $v < $MIN;
    return $v;
}

sub _ints {
    my ($v) = @_;
    invalid( 'v', 'the length must be the dimension of the signature' )->throw
        if ref $v ne 'ARRAY' || @{$v} != 16;
    for my $x ( @{$v} ) {
        invalid( 'v', 'a coefficient is not an i64 integer' )->throw
            if !defined $x
            || "$x" !~ /\A-?[0-9]+\z/xms
            || Math::BigInt->new("$x") > $MAX
            || Math::BigInt->new("$x") < $MIN;
    }
    return [ map { Math::BigInt->new("$_") } @{$v} ];
}

sub _floats {
    my ($v) = @_;
    invalid( 'v', 'the length must be the dimension of the signature' )->throw
        if ref $v ne 'ARRAY' || @{$v} != 16;
    for my $x ( @{$v} ) {
        invalid( 'v', 'a coefficient is NaN or infinite' )->throw
            if !defined $x || $x != $x || $x == 9**9**9 || $x == -9**9**9;
    }
    return [ map { big_ratio_from_f64($_) } @{$v} ];
}

# Checked sum of products; the fit test applies when the values are integers.
sub _quartic {
    my ( $v, $checked ) = @_;
    my $f = $checked ? \&_fit : sub { $_[0] };
    my ( $n, $aa, $bb, $ab ) = ( $v->[0] - $v->[0] ) x 4;
    for my $i ( 0 .. 7 ) {
        $n = $f->( $n + $f->( $v->[$i] * $v->[$i] ) );
        $n = $f->( $n + $f->( $v->[ $i + 8 ] * $v->[ $i + 8 ] ) );
        next if !$i;
        $aa = $f->( $aa + $f->( $v->[$i] * $v->[$i] ) );
        $bb = $f->( $bb + $f->( $v->[ $i + 8 ] * $v->[ $i + 8 ] ) );
        $ab = $f->( $ab + $f->( $v->[$i] * $v->[ $i + 8 ] ) );
    }
    my $t = $f->( $f->( $aa * $bb ) - $f->( $ab * $ab ) );
    $t = $f->( $t * 4 );
    return ( $f->( $f->( $n * $n ) - $t ), $n );
}

sub zero_divisor_quartic {
    my ($v) = @_;
    my ($d) = _quartic( _ints($v), 1 );
    return $d->numify;
}

sub left_determinant {
    my ($v) = @_;
    my ( $d, $n ) = _quartic( _ints($v), 1 );
    my $n2 = _fit( $n * $n );
    my $n4 = _fit( $n2 * $n2 );
    return _fit( $n4 * _fit( $d * $d ) )->numify;
}

sub is_zero_divisor {
    my ($v) = @_;
    my $a = _ints($v);
    return 0 if !grep { !$_->is_zero } @{$a};
    my ($d) = _quartic( $a, 1 );
    return $d->is_zero ? 1 : 0;
}

# Exact rational evaluation of the doubles: the answer is 1 or 0, never unknown.
sub is_zero_divisor_float {
    my ($v) = @_;
    my $a = _floats($v);
    return 0 if !grep { !$_->is_zero } @{$a};
    my ($d) = _quartic( $a, 0 );
    return $d->is_zero ? 1 : 0;
}

sub _left_matrix {
    my ($a) = @_;
    my $sig = Math::RiceMath::Algebras::Signature->SEDENION;
    return [
        map {
            my $i = $_;
            [   map {
                    my $k = $i ^ $_;
                    basis_product( $sig, $k, $_ )->[0] < 0 ? -$a->[$k] : $a->[$k]
                } 0 .. 15
            ]
        } 0 .. 15
    ];
}

# Fraction-free (Bareiss) reduction to reduced row echelon form; returns pivots and scale.
sub _reduce {
    my ( $m, $checked ) = @_;
    my ( @pivots, $prev );
    $prev = $m->[0][0] - $m->[0][0] + 1;
    for my $c ( 0 .. 15 ) {
        my $rank = @pivots;
        my $r    = $rank;
        $r++ while $r < 16 && $m->[$r][$c]->is_zero;
        next if $r == 16;
        @{$m}[ $r, $rank ] = @{$m}[ $rank, $r ];
        my $p = $m->[$rank][$c];
        for my $i ( 0 .. 15 ) {
            next if $i == $rank;
            my $f = $m->[$i][$c];
            next if $f->is_zero && $p == $prev;    # the row is unchanged
            for my $j ( 0 .. 15 ) {
                my $x = $f->is_zero ? $p * $m->[$i][$j] : $p * $m->[$i][$j] - $f * $m->[$rank][$j];
                $x = $x / $prev if $prev != 1;
                $m->[$i][$j] = $checked ? _fit($x) : $x;
            }
        }
        push @pivots, $c;
        $prev = $p;
    }
    return ( \@pivots, $prev );
}

sub _kernel {
    my ( $m, $pivots, $scale, $conv ) = @_;
    my %used = map { ( $_ => 1 ) } @{$pivots};
    my @basis;
    for my $f ( grep { !$used{$_} } 0 .. 15 ) {
        my @w = ( $scale - $scale ) x 16;
        $w[$f] = $scale;
        for my $r ( 0 .. $#{$pivots} ) { $w[ $pivots->[$r] ] = -$m->[$r][$f] }
        push @basis, [ map { $conv->($_) } @w ];
    }
    return \@basis;
}

sub _write {
    my ( $basis, $out ) = @_;
    invalid( 'out', 'the output has too few slots for the kernel basis' )->throw
        if ref $out ne 'ARRAY' || @{$out} < @{$basis};
    @{$out}[ 0 .. $#{$basis} ] = @{$basis};
    return scalar @{$basis};
}

sub annihilator {
    my ( $v, $out ) = @_;
    my $a = _ints($v);
    my ($d) = _quartic( $a, 1 );
    return 0 if !$d->is_zero;
    my $m = _left_matrix($a);
    my ( $pivots, $scale ) = _reduce( $m, 1 );
    return _write( _kernel( $m, $pivots, $scale, sub { $_[0]->numify } ), $out );
}

# The floating basis is the exact kernel of the doubles: the inputs are scaled to integers,
# each basis vector is divided by the gcd of its entries and rounded once per entry.
sub annihilator_float {
    my ( $v, $out ) = @_;
    my $a = _floats($v);
    my ($d) = _quartic( $a, 0 );
    return 0 if !$d->is_zero;
    my $lcm = Math::BigInt->new(1);
    for my $x ( @{$a} ) { $lcm = $lcm->copy->blcm( $x->denominator ) }
    my @ints = map { ( $_ * $lcm )->as_int } @{$a};
    my $m    = _left_matrix( \@ints );
    my ( $pivots, $scale ) = _reduce( $m, 0 );
    my $basis = _kernel( $m, $pivots, $scale, sub { $_[0] } );

    for my $w ( @{$basis} ) {
        my $g = Math::BigInt->bgcd( map { $_->copy->babs } @{$w} );
        $_ = big_ratio_to_f64( Math::BigRat->new( $_ / $g ) ) for @{$w};
    }
    return _write( $basis, $out );
}

sub zero_divisor_planes {
    my @planes;
    for my $i ( 0 .. 15 ) {
        for my $j ( $i + 1 .. 15 ) {
            my @v = (0) x 16;
            @v[ $i, $j ] = ( 1, 1 );
            push @planes, [ $i, $j ] if is_zero_divisor( \@v );
        }
    }
    return @planes;
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Sedenion - exact and checked Sedenion functions

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(left_determinant); print left_determinant( [ 2, (0) x 15 ] ), "\n";

=head1 DESCRIPTION

Zero divisors of the sedenions. C<zero_divisor_quartic> and C<left_determinant> give exact integer values. C<is_zero_divisor> and C<is_zero_divisor_float> test a sedenion. C<annihilator> and C<annihilator_float> give a kernel basis. C<zero_divisor_planes> lists the pairs C<[i,j]> with C<e_i + e_j> a zero divisor.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
