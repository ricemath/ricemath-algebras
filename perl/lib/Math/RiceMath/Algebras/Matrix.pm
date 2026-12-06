package Math::RiceMath::Algebras::Matrix;
use 5.020;
use strict;
use warnings;
use Exporter                            qw(import);
use Math::RiceMath::Algebras::Error     qw(invalid);
use Math::RiceMath::Algebras::Scalar    qw(scalar_type);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        qw(mul);
## no critic (Subroutines::ProtectPrivateSubs) -- Reuse checked coefficient validation and basis signs.
our $VERSION = '0.1.0';
our @EXPORT_OK
    = qw(left_mul_matrix right_mul_matrix cross7 two_term_zero_divisors is_zero_divisor_pair);

sub _matrix {
    my ( $on_left, $sig, $a, $out, $t ) = @_;
    $t //= scalar_type('f64');
    Math::RiceMath::Algebras::Cd::_element( $sig, 'a', $a, $t );
    my $n = $sig->dim;
    invalid( 'out', 'the output length must be at least the matrix size' )->throw
        if ref $out ne 'ARRAY' || @{$out} < $n * $n;
    for my $k ( 0 .. $n - 1 ) {
        for my $j ( 0 .. $n - 1 ) {
            my $i = $k ^ $j;
            my $sign
                = Math::RiceMath::Algebras::Cd::_sign( $sig, $on_left ? ( $i, $j ) : ( $j, $i ) );
            $out->[ $k * $n + $j ] = $t->mul( $a->[$i], $t->from_sign($sign) );
        }
    }
    return;
}
sub left_mul_matrix  { my (@args) = @_; return _matrix( 1, @args ) }
sub right_mul_matrix { my (@args) = @_; return _matrix( 0, @args ) }

sub cross7 {
    my ( $u, $v, $t ) = @_;
    $t //= scalar_type('f64');
    my $seven = Math::RiceMath::Algebras::Signature->standard(3);
    for my $pair ( [ 'u', $u ], [ 'v', $v ] ) {
        invalid( $pair->[0], 'the length must be 7' )->throw
            if ref $pair->[1] ne 'ARRAY' || @{ $pair->[1] } != 7;
        invalid( $pair->[0], 'a coefficient is NaN or infinite' )->throw
            if grep { !$t->is_valid($_) } @{ $pair->[1] };
    }
    my @out = (0) x 8;
    mul( $seven, [ 0, @{$u} ], [ 0, @{$v} ], \@out, $t );
    return [ @out[ 1 .. 7 ] ];
}

sub is_zero_divisor_pair {
    my ( $sig, $a, $b, $t ) = @_;
    $t //= scalar_type('f64');
    Math::RiceMath::Algebras::Cd::_element( $sig, 'a', $a, $t );
    Math::RiceMath::Algebras::Cd::_element( $sig, 'b', $b, $t );
    return 0 if !( grep { $_ != 0 } @{$a} ) || !( grep { $_ != 0 } @{$b} );
    my @out = (0) x $sig->dim;
    mul( $sig, $a, $b, \@out, $t );
    return ( grep { $_ != 0 } @out ) ? 0 : 1;
}

sub two_term_zero_divisors {
    my ( $sig, $out ) = @_;
    my $n = $sig->dim;
    my ( @signs, @pairs );
    for my $i ( 0 .. $n - 1 ) {
        push @signs, [ map { Math::RiceMath::Algebras::Cd::_sign( $sig, $i, $_ ) } 0 .. $n - 1 ];
        push @pairs, map { [ $i, $_ ] } $i + 1 .. $n - 1;
    }
    my $count = 0;
    for my $ab (@pairs) {
        my ( $i, $j ) = @{$ab};
        for my $s ( 1, -1 ) {
            for my $cd (@pairs) {
                my ( $k, $l ) = @{$cd};
                for my $t ( 1, -1 ) {
                    my %sum;
                    $sum{ $i ^ $k } += $signs[$i][$k];
                    $sum{ $i ^ $l } += $t * $signs[$i][$l];
                    $sum{ $j ^ $k } += $s * $signs[$j][$k];
                    $sum{ $j ^ $l } += $s * $t * $signs[$j][$l];
                    next                                        if grep { $_ != 0 } values %sum;
                    $out->[$count] = [ $i, $j, $s, $k, $l, $t ] if $count < @{$out};
                    $count++;
                }
            }
        }
    }
    return $count;
}
1;
__END__

=head1 NAME

Math::RiceMath::Algebras::Matrix - multiplication matrices and zero divisors

=head1 DESCRIPTION

C<left_mul_matrix(sig,a,out)> and C<right_mul_matrix(sig,a,out)> write row-major
matrices with dim squared slots. Extra slots stay intact. C<cross7(u,v)> returns
seven coefficients of the imaginary standard-octonion product.
C<is_zero_divisor_pair(sig,a,b)> returns true only for nonzero operands whose
ordered product is exactly zero. These functions accept an optional final
scalar type (default f64); i64 checks every integer step and f32 rounds each step.
InvalidInput names invalid inputs in argument order, then short out;
NoValue means intermediate overflow.

C<two_term_zero_divisors(sig,out)> returns the total count of ordered two-term
pairs, writing C<[i,j,s,k,l,t]> into available array slots. The search order is
i,j,s,k,l,t with iE<lt>j, kE<lt>l and signs 1,-1. Empty or truncated outputs
still return the full count; unused slots remain intact. This searches only
two-term elements and has no arithmetic error.

=cut
