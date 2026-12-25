package Math::RiceMath::Algebras::Symmetry;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
use strict;
use warnings;
use Exporter                            qw(import);
use POSIX                               ();
use Math::RiceMath::Algebras::Error     qw(invalid no_value fit);
use Math::RiceMath::Algebras::Scalar    qw(scalar_type);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        qw(mul);
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(derivation_matrix is_derivation derivation_defect is_automorphism
    automorphism_defect derivation_basis automorphism_from_triple automorphism_from_triple_float
    exp_derivation triality_matrices triality_identity_holds);

my @PAIRS = (
    [ 1, 2 ], [ 1, 3 ], [ 1, 4 ], [ 1, 5 ], [ 1, 6 ], [ 1, 7 ], [ 2, 3 ], [ 2, 4 ],
    [ 2, 5 ], [ 2, 6 ], [ 2, 7 ], [ 4, 5 ], [ 4, 6 ], [ 4, 7 ]
);

my $FAST = bless { exact => scalar_type('i64') }, 'Math::RiceMath::Algebras::Symmetry::FastInt';

sub _type { my ($float) = @_; return $float ? scalar_type('f64') : $FAST }

sub _unit {
    my ( $t, $k ) = @_;
    return [ map { $_ == $k ? $t->one : $t->zero } 0 .. 7 ];
}

sub _omul {
    my ( $t, $a, $b ) = @_;
    my @out = ( $t->zero ) x 8;
    mul( Math::RiceMath::Algebras::Signature->OCTONION, $a, $b, \@out, $t );
    return \@out;
}

sub _vsub {
    my ( $t, $a, $b ) = @_;
    return [ map { $t->sub_( $a->[$_], $b->[$_] ) } 0 .. 7 ];
}

sub _dot {
    my ( $t, $a, $b ) = @_;
    my $s = $t->zero;
    $s = $t->add( $s, $t->mul( $a->[$_], $b->[$_] ) ) for 0 .. 7;
    return $s;
}

sub _apply {
    my ( $t, $m, $x ) = @_;
    return [ map { _dot( $t, $m->[$_], $x ) } 0 .. 7 ];
}

sub _matmul {
    my ( $t, $a, $b ) = @_;
    my @out;
    for my $i ( 0 .. 7 ) {
        for my $j ( 0 .. 7 ) {
            my $s = $t->zero;
            $s = $t->add( $s, $t->mul( $a->[$i][$_], $b->[$_][$j] ) ) for 0 .. 7;
            $out[$i][$j] = $s;
        }
    }
    return \@out;
}

sub _check_matrix {
    my ( $t, $m ) = @_;
    invalid( 'm', 'the matrix must be 8 by 8' )->throw
        if ref $m ne 'ARRAY' || @{$m} != 8 || grep { ref $_ ne 'ARRAY' || @{$_} != 8 } @{$m};
    for my $v ( map { @{$_} } @{$m} ) {
        invalid( 'm', 'a coefficient is not finite' )->throw if !$t->is_valid($v);
    }
    return;
}

sub _check_vector {
    my ( $t, $name, $v ) = @_;
    invalid( $name, 'the length must be 8' )->throw if ref $v ne 'ARRAY' || @{$v} != 8;
    for my $x ( @{$v} ) {
        invalid( $name, 'a coefficient is not finite' )->throw if !$t->is_valid($x);
    }
    return;
}

sub _derivation {
    my ( $t, $a, $b ) = @_;
    _check_vector( $t, 'a', $a );
    _check_vector( $t, 'b', $b );
    my $three = $t->add( $t->add( $t->one, $t->one ), $t->one );
    my $ab    = _omul( $t, $a, $b );
    my $c     = _vsub( $t, $ab, _omul( $t, $b, $a ) );
    my @out;
    for my $j ( 0 .. 7 ) {
        my $x  = _unit( $t, $j );
        my $t1 = _vsub( $t, _omul( $t, $c,  $x ), _omul( $t, $x, $c ) );
        my $t2 = _vsub( $t, _omul( $t, $ab, $x ), _omul( $t, $a, _omul( $t, $b, $x ) ) );
        $out[$_][$j] = $t->sub_( $t1->[$_], $t->mul( $three, $t2->[$_] ) ) for 0 .. 7;
    }
    return \@out;
}

sub derivation_matrix { my ( $a, $b ) = @_; return _derivation( _type(0), $a, $b ) }

sub _gap {
    my ( $t, $m, $i, $j, $auto ) = @_;
    my ( $ei, $ej )              = ( _unit( $t, $i ), _unit( $t, $j ) );
    my ( $mi, $mj )              = ( _apply( $t, $m, $ei ), _apply( $t, $m, $ej ) );
    my $lhs = _apply( $t, $m, _omul( $t, $ei, $ej ) );
    my $rhs;
    if ($auto) { $rhs = _omul( $t, $mi, $mj ) }
    else {
        my ( $p, $q ) = ( _omul( $t, $mi, $ej ), _omul( $t, $ei, $mj ) );
        $rhs = [ map { $t->add( $p->[$_], $q->[$_] ) } 0 .. 7 ];
    }
    return _vsub( $t, $lhs, $rhs );
}

sub _all_gaps {
    my ( $t, $m, $auto ) = @_;
    _check_matrix( $t, $m );
    for my $i ( 0 .. 7 ) {
        for my $j ( 0 .. 7 ) {
            return 0 if grep { $_ != 0 } @{ _gap( $t, $m, $i, $j, $auto ) };
        }
    }
    return 1;
}

sub _largest {
    my ( $t, $m, $auto ) = @_;
    _check_matrix( $t, $m );
    my $worst = 0.0;
    for my $i ( 0 .. 7 ) {
        for my $j ( 0 .. 7 ) {
            for my $v ( @{ _gap( $t, $m, $i, $j, $auto ) } ) { $worst = abs $v if abs $v > $worst }
        }
    }
    return $worst;
}

sub is_derivation       { my ($m) = @_; return _all_gaps( _type(0), $m, 0 ) }
sub is_automorphism     { my ($m) = @_; return _all_gaps( _type(0), $m, 1 ) }
sub derivation_defect   { my ($m) = @_; return _largest( _type(1), $m, 0 ) }
sub automorphism_defect { my ($m) = @_; return _largest( _type(1), $m, 1 ) }

sub derivation_basis {
    my $t = _type(0);
    return [ map { _derivation( $t, _unit( $t, $_->[0] ), _unit( $t, $_->[1] ) ) } @PAIRS ];
}

sub _word {
    my ( $t, $k, $g ) = @_;
    my @w = ( $g->[0], $g->[1], undef, $g->[2], undef, undef, undef );
    return $w[$k] if defined $w[$k];
    return _omul( $t, $g->[0], $g->[1] ) if $k == 2;
    return _omul( $t, $g->[0], $g->[2] ) if $k == 4;
    return _omul( $t, $g->[1], $g->[2] ) if $k == 5;
    return _omul( $t, _omul( $t, $g->[0], $g->[1] ), $g->[2] );
}

sub _triple_matrix {
    my ( $t, $u ) = @_;
    my $base = [ _unit( $t, 1 ), _unit( $t, 2 ), _unit( $t, 4 ) ];
    my @cols;
    $cols[0] = _unit( $t, 0 );
    for my $k ( 0 .. 6 ) {
        my ( $src, $image ) = ( _word( $t, $k, $base ), _word( $t, $k, $u ) );
        my ($idx) = grep { $src->[$_] != 0 } 0 .. 7;
        no_value('a word of the generators is zero')->throw if !defined $idx;
        $cols[$idx] = $src->[$idx] == 1 ? $image : [ map { fit( $t->checked_neg($_) ) } @{$image} ];
    }
    return [
        map {
            my $i = $_;
            [ map { $cols[$_][$i] } 0 .. 7 ]
        } 0 .. 7
    ];
}

sub _triple_gaps {
    my ( $t, $u ) = @_;
    invalid( 'u', 'three vectors of 8 numbers are needed' )->throw
        if ref $u ne 'ARRAY' || @{$u} != 3;
    _check_vector( $t, 'u', $_ ) for @{$u};
    my ( $u1, $u2, $u3 ) = @{$u};
    return (
        $u1->[0],
        $u2->[0],
        $u3->[0],
        _dot( $t, $u1, $u2 ),
        _dot( $t, $u1, $u3 ),
        _dot( $t, $u2, $u3 ),
        $t->sub_( _dot( $t, $u1, $u1 ), $t->one ),
        $t->sub_( _dot( $t, $u2, $u2 ), $t->one ),
        $t->sub_( _dot( $t, $u3, $u3 ), $t->one ),
        _dot( $t, $u3, _omul( $t, $u1, $u2 ) ),
    );
}

sub automorphism_from_triple {
    my ($u) = @_;
    my $t = _type(0);
    invalid( 'u', 'not a basic triple of unit imaginary octonions' )->throw
        if grep { $_ != 0 } _triple_gaps( $t, $u );
    return _triple_matrix( $t, $u );
}

sub automorphism_from_triple_float {
    my ( $u, $tol ) = @_;
    my $t = _type(1);
    invalid( 'tol', 'must be finite and not negative' )->throw
        if !defined $tol || !$t->is_finite($tol) || $tol < 0;
    invalid( 'u', 'not a basic triple of unit imaginary octonions' )->throw
        if grep { abs $_ > $tol } _triple_gaps( $t, $u );
    return _triple_matrix( $t, $u );
}

sub exp_derivation {
    my ($d) = @_;
    my $t = _type(1);
    _check_matrix( $t, $d );
    my $norm = 0.0;
    for my $row ( @{$d} ) {
        my $s = 0.0;
        $s    = $t->add( $s, abs $_ ) for @{$row};
        $norm = $s if $s > $norm;
    }
    my $scale = 0;
    while ( $norm > 0.5 && $scale < 2000 ) { $norm *= 0.5; $scale++ }
    my $a = [
        map {
            [ map { POSIX::ldexp( $_, -$scale ) } @{$_} ]
        } @{$d}
    ];
    my $ident = [
        map {
            my $i = $_;
            [ map { $_ == $i ? 1.0 : 0.0 } 0 .. 7 ]
        } 0 .. 7
    ];
    my ( $sum, $term ) = ( $ident, $ident );
    for my $k ( 1 .. 24 ) {
        $term = _matmul( $t, $term, $a );
        for my $i ( 0 .. 7 ) {
            for my $j ( 0 .. 7 ) {
                $term->[$i][$j] /= $k;
            }
        }
        $sum = [
            map {
                my $i = $_;
                [ map { $t->add( $sum->[$i][$_], $term->[$i][$_] ) } 0 .. 7 ]
            } 0 .. 7
        ];
    }
    $sum = _matmul( $t, $sum, $sum ) for 1 .. $scale;
    return ( $sum, _largest( $t, $sum, 1 ) );
}

sub triality_matrices {
    my ($u) = @_;
    my $t = _type(0);
    _check_vector( $t, 'u', $u );
    my ( @l, @r );
    for my $j ( 0 .. 7 ) {
        my $e = _unit( $t, $j );
        my ( $lc, $rc ) = ( _omul( $t, $u, $e ), _omul( $t, $e, $u ) );
        for my $i ( 0 .. 7 ) {
            $l[$i][$j] = $lc->[$i];
            $r[$i][$j] = $rc->[$i];
        }
    }
    return [ \@l, \@r, _matmul( $t, \@l, \@r ) ];
}

sub triality_identity_holds {
    my ( $u, $x, $y ) = @_;
    my $t = _type(0);
    _check_vector( $t, $_->[0], $_->[1] ) for [ u => $u ], [ x => $x ], [ y => $y ];
    my $lhs = _omul( $t, _omul( $t, $u, _omul( $t, $x, $y ) ), $u );
    my $rhs = _omul( $t, _omul( $t, $u, $x ), _omul( $t, $y, $u ) );
    return ( grep { $lhs->[$_] != $rhs->[$_] } 0 .. 7 ) ? 0 : 1;
}

1;

## no critic (Modules::ProhibitMultiplePackages) -- the fast i64 type is private to this file
package Math::RiceMath::Algebras::Symmetry::FastInt;
use strict;
use warnings;
use Math::RiceMath::Algebras::Error qw(fit);
my $LIMIT = 2**52;

# Native integers are exact below 2**52; larger values go through the checked i64 type.
sub zero      { return 0 }
sub one       { return 1 }
sub is_valid  { return 1 }
sub is_finite { return 1 }

sub _op {
    my ( $self, $op, $x, $y ) = @_;
    my $r = $op eq 'add' ? $x + $y : $op eq 'sub' ? $x - $y : $x * $y;
    return 0 + $r if abs $r < $LIMIT && abs $x < $LIMIT && abs $y < $LIMIT;
    my $m = "checked_$op";
    return $self->{exact}->$m( $x, $y );
}
sub checked_add { my ( $self, $x, $y ) = @_; return $self->_op( 'add', $x, $y ) }
sub checked_sub { my ( $self, $x, $y ) = @_; return $self->_op( 'sub', $x, $y ) }
sub checked_mul { my ( $self, $x, $y ) = @_; return $self->_op( 'mul', $x, $y ) }
sub checked_neg { my ( $self, $x )     = @_; return $self->{exact}->checked_neg($x) }
sub add         { my ( $self, $x, $y ) = @_; return fit( $self->checked_add( $x, $y ) ) }
sub sub_        { my ( $self, $x, $y ) = @_; return fit( $self->checked_sub( $x, $y ) ) }
sub mul         { my ( $self, $x, $y ) = @_; return fit( $self->checked_mul( $x, $y ) ) }

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Symmetry - derivations, automorphisms and triality of the octonions

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(derivation_matrix is_derivation);
    my $d = derivation_matrix( [ 0, 1, (0) x 6 ], [ 0, 0, 1, (0) x 5 ] );
    print is_derivation($d), "\n";

=head1 DESCRIPTION

A map of the 8-space is an array of 8 rows of 8 numbers; C<$m-E<gt>[$i][$j]> is coefficient C<$i> of the image of C<e_j>. C<derivation_matrix>, C<is_derivation>, C<is_automorphism>, C<derivation_basis>, C<automorphism_from_triple>, C<triality_matrices> and C<triality_identity_holds> use i64 integers and throw C<NoValue> on overflow. C<derivation_defect>, C<automorphism_defect>, C<automorphism_from_triple_float> and C<exp_derivation> use doubles. All values are dimensionless.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
