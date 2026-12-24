package Math::RiceMath::Algebras::Fast;
use 5.020;
## no critic (Subroutines::ProtectPrivateSubs) -- Reuse the port's checked input validation.
## no critic (Subroutines::ProhibitManyArgs) -- Retains the Rust argument order.
use strict;
use warnings;
use Exporter                            qw(import);
use Math::RiceMath::Algebras::Error     qw(invalid fit);
use Math::RiceMath::Algebras::Scalar    qw(scalar_type);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(quaternion_mul octonion_mul split_octonion_mul);

# Each helper is checked: a partial sum can overflow although the plain product does not.
sub _ops {
    my ($t) = @_;
    return (
        sub { fit( $t->checked_add( $_[0], $_[1] ) ) },
        sub { fit( $t->checked_sub( $_[0], $_[1] ) ) },
        sub { fit( $t->checked_mul( $_[0], $_[1] ) ) },
        sub { fit( $t->checked_neg( $_[0] ) ) },
    );
}

# Complex product with 3 multiplications.
sub _cm {
    my ( $o, $x, $y )       = @_;
    my ( $add, $sub, $mul ) = @{$o};
    my ( $a, $b )           = @{$x};
    my ( $c, $d )           = @{$y};
    my $k1 = $mul->( $c, $add->( $a, $b ) );
    my $k2 = $mul->( $a, $sub->( $d, $c ) );
    my $k3 = $mul->( $b, $add->( $c, $d ) );
    return [ $sub->( $k1, $k3 ), $add->( $k1, $k2 ) ];
}

sub _cconj { my ( $o, $x ) = @_; return [ $x->[0], $o->[3]->( $x->[1] ) ] }

sub _vadd {
    my ( $o, $x, $y, $minus ) = @_;
    my $f = $minus ? $o->[1] : $o->[0];
    return [ map { $f->( $x->[$_], $y->[$_] ) } 0 .. $#{$x} ];
}

# Quaternion product with 12 multiplications.
sub _qm {
    my ( $o, $a, $b ) = @_;
    my ( $x, $y )     = ( [ @{$a}[ 0, 1 ] ], [ @{$a}[ 2, 3 ] ] );
    my ( $z, $w )     = ( [ @{$b}[ 0, 1 ] ], [ @{$b}[ 2, 3 ] ] );
    my $lo = _vadd( $o, _cm( $o, $x, $z ), _cm( $o, _cconj( $o, $w ), $y ), 1 );
    my $hi = _vadd( $o, _cm( $o, $w, $x ), _cm( $o, $y, _cconj( $o, $z ) ), 0 );
    return [ @{$lo}, @{$hi} ];
}

sub _qconj {
    my ( $o, $a ) = @_;
    return [ $a->[0], map { $o->[3]->( $a->[$_] ) } 1 .. 3 ];
}

sub _check {
    my ( $sig, $a, $b, $out, $type ) = @_;
    Math::RiceMath::Algebras::Cd::_element( $sig, 'a', $a, $type );
    Math::RiceMath::Algebras::Cd::_element( $sig, 'b', $b, $type );
    Math::RiceMath::Algebras::Cd::_out( $sig, $out );
    return;
}

sub quaternion_mul {
    my ( $a, $b, $out, $type ) = @_;
    $type //= scalar_type('f64');
    my $sig = Math::RiceMath::Algebras::Signature->QUATERNION;
    _check( $sig, $a, $b, $out, $type );
    my @o = _ops($type);
    @{$out}[ 0 .. 3 ] = @{ _qm( \@o, $a, $b ) };
    return;
}

sub _double {
    my ( $sig, $minus, $a, $b, $out, $type ) = @_;
    $type //= scalar_type('f64');
    _check( $sig, $a, $b, $out, $type );
    my @o = _ops($type);
    my ( $al, $ah ) = ( [ @{$a}[ 0 .. 3 ] ], [ @{$a}[ 4 .. 7 ] ] );
    my ( $cl, $ch ) = ( [ @{$b}[ 0 .. 3 ] ], [ @{$b}[ 4 .. 7 ] ] );
    my $lo = _vadd( \@o, _qm( \@o, $al, $cl ), _qm( \@o, _qconj( \@o, $ch ), $ah ), $minus );
    my $hi = _vadd( \@o, _qm( \@o, $ch, $al ), _qm( \@o, $ah, _qconj( \@o, $cl ) ), 0 );
    @{$out}[ 0 .. 7 ] = ( @{$lo}, @{$hi} );
    return;
}

sub octonion_mul {
    my ( $a, $b, $out, $type ) = @_;
    return _double( Math::RiceMath::Algebras::Signature->OCTONION, 1, $a, $b, $out, $type );
}

sub split_octonion_mul {
    my ( $a, $b, $out, $type ) = @_;
    return _double( Math::RiceMath::Algebras::Signature->SPLIT_OCTONION, 0, $a, $b, $out, $type );
}
1;
__END__

=head1 NAME

Math::RiceMath::Algebras::Fast - products with fewer multiplications

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Fast qw(quaternion_mul);
    my @out = (0) x 4; quaternion_mul( [ 1, 2, 3, 4 ], [ 5, 6, 7, 8 ], \@out );

=head1 DESCRIPTION

C<quaternion_mul($a,$b,\@out[,$t])> uses 12 multiplications. C<octonion_mul> and C<split_octonion_mul> take two 8-coefficient elements and use 48. The results equal C<mul> in exact arithmetic (type C<i64>). With floats the rounding error is larger, because sums come before the multiplications. A partial sum can overflow where C<mul> does not; that throws C<NoValue>. A wrong length or a NaN or infinite coefficient throws C<InvalidInput>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
