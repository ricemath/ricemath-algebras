package Math::RiceMath::Algebras::OctonionTable;
use 5.020;
## no critic (Subroutines::ProtectPrivateSubs) -- Reuse the port's checked input validation.
use strict;
use warnings;
use Exporter                            qw(import);
use Math::RiceMath::Algebras::Error     qw(invalid fit);
use Math::RiceMath::Algebras::Scalar    qw(scalar_type);
use Math::RiceMath::Algebras::Signature ();
use Math::RiceMath::Algebras::Cd        ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(octonion_table octonion_table_doubling octonion_table_cycling
    octonion_table_product octonion_table_validate octonion_table_to_crate
    octonion_table_from_crate);

sub _sig { return Math::RiceMath::Algebras::Signature->OCTONION }

sub octonion_table {
    my ($t) = @_;
    return [ map { [ @{$_} ] } @{$t} ];
}

sub octonion_table_cycling {
    return [
        [ 1, 2, 4 ],
        [ 2, 3, 5 ],
        [ 3, 4, 6 ],
        [ 4, 5, 7 ],
        [ 5, 6, 1 ],
        [ 6, 7, 2 ],
        [ 7, 1, 3 ]
    ];
}

sub octonion_table_doubling {
    my @t;
    for my $p ( [ 1, 2 ], [ 1, 4 ], [ 1, 6 ], [ 2, 4 ], [ 2, 5 ], [ 3, 4 ], [ 3, 5 ] ) {
        my ( $a, $b ) = @{$p};
        my $s = Math::RiceMath::Algebras::Cd::basis_product( _sig(), $a, $b )->[0];
        push @t, $s > 0 ? [ $a, $b, $a ^ $b ] : [ $b, $a, $a ^ $b ];
    }
    return \@t;
}

# The 8 by 8 grid of [sign,index], or an error for a bad table.
sub _grid {
    my ($t) = @_;
    invalid( 'triples', 'seven triples are needed' )->throw
        if ref $t ne 'ARRAY' || @{$t} != 7;
    my @g;
    for my $i ( 0 .. 7 ) { $g[0][$i] = [ 1, $i ]; $g[$i][0] = [ 1, $i ] }
    for my $i ( 1 .. 7 ) { $g[$i][$i] = [ -1, 0 ] }
    for my $tr ( @{$t} ) {
        invalid( 'triples', 'each triple needs 3 distinct units 1 to 7' )->throw
            if ref $tr ne 'ARRAY' || @{$tr} != 3;
        my ( $a, $b, $c ) = @{$tr};
        for my $x ( [ $a, $b, $c ], [ $b, $c, $a ], [ $c, $a, $b ] ) {
            my ( $p, $q, $r ) = @{$x};
            invalid( 'triples', 'each triple needs 3 distinct units 1 to 7' )->throw
                if grep { !defined $_ || !/\A[1-7]\z/xms } $p, $q, $r;
            invalid( 'triples', 'each triple needs 3 distinct units 1 to 7' )->throw
                if $p == $q || $q == $r || $p == $r;
            for my $e ( [ $p, $q, 1 ], [ $q, $p, -1 ] ) {
                invalid( 'triples', 'a pair of units is in two triples' )->throw
                    if $g[ $e->[0] ][ $e->[1] ];
                $g[ $e->[0] ][ $e->[1] ] = [ $e->[2], $r ];
            }
        }
    }
    for my $i ( 1 .. 7 ) {
        for my $j ( 1 .. 7 ) {
            invalid( 'triples', 'a pair of units is in no triple' )->throw if !$g[$i][$j];
        }
    }
    return \@g;
}

sub octonion_table_product {
    my ( $t, $i, $j ) = @_;
    for my $p ( [ 'i', $i ], [ 'j', $j ] ) {
        invalid( $p->[0], 'must be below 8' )->throw
            if !defined $p->[1] || $p->[1] !~ /\A[0-9]+\z/xms || $p->[1] >= 8;
    }
    return [ @{ _grid($t)->[$i][$j] } ];
}

sub octonion_table_validate {
    my ($t)   = @_;
    my $g     = _grid($t);
    my $assoc = sub {
        my ( $a, $b, $c ) = @_;
        my ( $s1, $k1 ) = @{ $g->[$a][$b] };
        my ( $s2, $k2 ) = @{ $g->[$k1][$c] };
        my ( $t1, $l1 ) = @{ $g->[$b][$c] };
        my ( $t2, $l2 ) = @{ $g->[$a][$l1] };
        return $k2 == $l2 ? $s1 * $s2 - $t1 * $t2 : undef;
    };
    for my $a ( 0 .. 7 ) {
        for my $b ( 0 .. 7 ) {
            for my $c ( 0 .. 7 ) {
                my ( $d, $e, $f )
                    = ( $assoc->( $a, $b, $c ), $assoc->( $b, $a, $c ), $assoc->( $a, $c, $b ) );
                invalid( 'triples', 'the table is not an octonion algebra' )->throw
                    if !defined $d || !defined $e || !defined $f || $d != -$e || $d != -$f;
            }
        }
    }
    return 1;
}

sub _prod {
    my ( $p, $q ) = @_;
    my $s = Math::RiceMath::Algebras::Cd::basis_product( _sig(), $p->[1], $q->[1] )->[0];
    return [ $p->[0] * $q->[0] * $s, $p->[1] ^ $q->[1] ];
}

sub _close_map {
    my ( $g, $f ) = @_;
    for ( 1 .. 3 ) {
        for my $i ( 0 .. 7 ) {
            for my $j ( 0 .. 7 ) {
                next if !$f->[$i] || !$f->[$j];
                my ( $s, $k ) = @{ $g->[$i][$j] };
                my $r = _prod( $f->[$i], $f->[$j] );
                $f->[$k] //= [ $r->[0] * $s, $r->[1] ];
            }
        }
    }
    return if grep { !$_ } @{$f}[ 0 .. 7 ];
    my $seen = 0;
    $seen |= 1 << $_->[1] for @{$f}[ 0 .. 7 ];
    return if $seen != 0xff;
    for my $i ( 0 .. 7 ) {
        for my $j ( 0 .. 7 ) {
            my ( $s, $k ) = @{ $g->[$i][$j] };
            my $r    = _prod( $f->[$i], $f->[$j] );
            my $want = $f->[$k];
            return if $r->[0] != $want->[0] * $s || $r->[1] != $want->[1];
        }
    }
    return [ @{$f}[ 0 .. 7 ] ];
}

sub _crate_map {
    my ($t) = @_;
    octonion_table_validate($t);
    my $g = _grid($t);
    my ( $a, $b ) = @{ $t->[0] }[ 0, 1 ];
    my ($d) = grep { $_ != $a && $_ != $b && $_ != $g->[$a][$b][1] } 1 .. 7;
    my @units = map { ( [ 1, $_ ], [ -1, $_ ] ) } 1 .. 7;
    for my $ia (@units) {
        for my $ib (@units) {
            for my $id (@units) {
                my @f = ( [ 1, 0 ] );
                @f[ $a, $b, $d ] = ( $ia, $ib, $id );
                my $m = _close_map( $g, \@f );
                return $m if $m;
            }
        }
    }
    invalid( 'triples', 'no isomorphism to the crate table found' )->throw;
    return;
}

sub _convert {
    my ( $t, $x, $out, $type, $inverse ) = @_;
    $type //= scalar_type('f64');
    Math::RiceMath::Algebras::Cd::_element( _sig(), 'x', $x, $type );
    Math::RiceMath::Algebras::Cd::_out( _sig(), $out );
    my $map = _crate_map($t);
    my @res = ( $type->zero ) x 8;
    for my $a ( 0 .. 7 ) {
        my ( $s, $k ) = @{ $map->[$a] };
        my ( $src, $dst ) = $inverse ? ( $k, $a ) : ( $a, $k );
        $res[$dst] = $s < 0 ? fit( $type->checked_neg( $x->[$src] ) ) : $x->[$src];
    }
    @{$out}[ 0 .. 7 ] = @res;
    return;
}

sub octonion_table_to_crate {
    my ( $t, $x, $out, $type ) = @_;
    return _convert( $t, $x, $out, $type, 0 );
}

sub octonion_table_from_crate {
    my ( $t, $x, $out, $type ) = @_;
    return _convert( $t, $x, $out, $type, 1 );
}
1;
__END__

=head1 NAME

Math::RiceMath::Algebras::OctonionTable - octonion multiplication tables

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::OctonionTable qw(octonion_table_cycling octonion_table_validate);
    octonion_table_validate( octonion_table_cycling() );

=head1 DESCRIPTION

A table is a reference to seven triples C<[a,b,c]> of the units 1 to 7 with C<e_a e_b = e_c>. C<octonion_table_doubling()> is the table of C<mul> with C<Signature()-E<gt>OCTONION>; C<octonion_table_cycling()> has the triples C<(i,i+1,i+3)> modulo 7. C<octonion_table(\@triples)> copies a table without checks. C<octonion_table_product($t,$i,$j)> returns C<[$sign,$index]>. C<octonion_table_validate($t)> returns 1 or throws C<InvalidInput> named C<triples>. C<octonion_table_to_crate($t,\@x,\@out[,$type])> converts 8 coefficients on the units of the table to the convention of this library; C<octonion_table_from_crate> is the inverse. The coefficients have no unit.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
