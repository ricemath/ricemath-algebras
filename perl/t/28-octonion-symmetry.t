package main;
use 5.020;
## no critic (ErrorHandling::RequireCheckingReturnValueOfEval) -- The tests read `$@` after `eval`.
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Fixture row mapping reads best as a block.
## no critic (ControlStructures::ProhibitCascadingIfElse) -- Fixture kind dispatch is a flat list.
use strict;
use warnings;
use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Fixture                  qw(read_table);
use Math::RiceMath::Algebras qw(Signature derivation_matrix is_derivation derivation_defect
    is_automorphism automorphism_defect derivation_basis automorphism_from_triple
    automorphism_from_triple_float exp_derivation triality_matrices triality_identity_holds
    is_zero_divisor_in annihilator_in is_zero_divisor_float_in annihilator_float_in
    two_term_zero_divisor_count two_term_zero_divisor_planes annihilator_angles
    zero_divisor_from_octonions zero_divisor_work_len mul);

sub ints {
    my ($t) = @_;
    return [ map { 0 + $_ } split /;/xms, $t ];
}

sub rows8 {
    my ($t) = @_;
    my $f = ints($t);
    return [ map { my $i = $_; [ @{$f}[ 8 * $i .. 8 * $i + 7 ] ] } 0 .. 7 ];
}

sub flat {
    my ($m) = @_;
    return join q{;}, map { @{$_} } @{$m};
}
sub text { my ($t) = @_; return $t ? 'True' : 'False' }

# Given the generated rows, when each function runs, then the text equals the fixture result.
my %seen;
for my $r ( @{ read_table('octonion_symmetry.tsv') } ) {
    my ( $f, $a, $want ) = @{$r}{qw(fn args result)};
    my @p = split /[|]/xms, $a;
    $seen{$f}++;
    my $got;
    if ( $f eq 'derivation_basis' ) {
        $got = join q{|}, map { flat($_) } @{ derivation_basis() };
    }
    elsif ( $f eq 'derivation_matrix' ) {
        $got = flat( derivation_matrix( ints( $p[0] ), ints( $p[1] ) ) );
    }
    elsif ( $f eq 'is_derivation' )   { $got = text( is_derivation( rows8($a) ) ) }
    elsif ( $f eq 'is_automorphism' ) { $got = text( is_automorphism( rows8($a) ) ) }
    elsif ( $f eq 'automorphism_from_triple' ) {
        my $m = eval {
            automorphism_from_triple( [ map { ints($_) } @p ] );
        };
        $got = $m ? flat($m) : 'InvalidInput:' . $@->name;
    }
    elsif ( $f eq 'automorphism_from_triple_float' ) {
        my $tol = shift @p;
        $got = flat(
            automorphism_from_triple_float(
                [   map {
                        [ map { $_ * 1.0 } @{ ints($_) } ]
                    } @p
                ],
                $tol
            )
        );
    }
    elsif ( $f eq 'triality_matrices' ) {
        $got = join q{|}, map { flat($_) } @{ triality_matrices( ints($a) ) };
    }
    elsif ( $f eq 'triality_identity_holds' ) {
        $got = text( triality_identity_holds( map { ints($_) } @p ) );
    }
    elsif ( $f eq 'exp_derivation' ) {
        my ( $m, $defect ) = exp_derivation(
            [   map {
                    [ map { $_ / 4 } @{$_} ]
                } @{ rows8( $p[0] ) }
            ]
        );
        ok( $defect < 1e-12, "defect $r->{case}" );
        my @w = split /;/xms, $want;
        my @g = map { @{$_} } @{$m};
        ok( !( grep { abs( $g[$_] - $w[$_] ) > 1e-12 } 0 .. 63 ), "exp_derivation $r->{case}" );
        next;
    }
    else {
        my $m = [
            map {
                [ map { $_ * 1.0 } @{$_} ]
            } @{ rows8($a) }
        ];
        my $d = $f eq 'derivation_defect' ? derivation_defect($m) : automorphism_defect($m);
        ok( abs( $d - $want ) < 1e-12, "$f $r->{case}" );
        next;
    }
    is( $got, $want, "$f $r->{case}" );
}
is( scalar keys %seen, 11, 'every symmetry function has a replay' );

# Given an overflow, when a symmetry function runs, then it throws NoValue.
my $big = 2**62;
ok( !eval { derivation_matrix( [ 0, $big, (0) x 6 ], [ 0, 0, $big, (0) x 5 ] ); 1 },
    'overflow throws' );
is( $@->kind, 'NoValue', 'overflow is NoValue' );

# Given every 100th row of the angle fixture (the exact kernel is slow in Perl), then the angles agree to 1e-10.
for my $r ( grep { $_->{case} % 100 == 0 } @{ read_table('annihilator_angles.tsv') } ) {
    my $got = annihilator_angles( [ map { $_ * 1.0 } @{ ints( $r->{v} ) } ],
        [ map { $_ * 1.0 } @{ ints( $r->{u} ) } ] );
    my @w = split /;/xms, $r->{angles};
    ok( !( grep { abs( $got->[$_] - $w[$_] ) > 1e-10 } 0 .. 3 ), "angles $r->{case}" );
}

# Given dimension 32, when the counts run, then they are 588 elements in 294 planes.
is( [ two_term_zero_divisor_count(5) ], [ 588, 294 ], 'dimension 32 counts' );
is( [ two_term_zero_divisor_count(4) ], [ 84,  42 ],  'dimension 16 counts' );
my @planes = (undef) x 294;
is( two_term_zero_divisor_planes( 5, \@planes ), 294,       'dimension 32 planes' );
is( $planes[0],                                  [ 1, 10 ], 'first plane' );
ok( !eval { two_term_zero_divisor_count(7); 1 }, 'levels above 6 fail' );
is( zero_divisor_work_len(5), 1024, 'work length' );
my $sig = Signature()->standard(5);
my @v   = (0) x 32;
@v[ 1, 10 ] = ( 1, 1 );
is( is_zero_divisor_in( $sig, 'left', \@v ), 1, 'exact test' );
my @kernel = (undef) x 32;
my $n      = annihilator_in( $sig, 'left', \@v, \@kernel );
ok( $n > 0, 'exact kernel' );
my @prod = (0) x 32;
mul( $sig, \@v, [ map { 0 + $_ } @{ $kernel[0] } ],
    \@prod, Math::RiceMath::Algebras::Scalar::scalar_type('i64') );
is( [ grep { $_ != 0 } @prod ], [], 'kernel vector annihilates' );
is( is_zero_divisor_float_in( $sig, 'left', [ map { $_ * 1.0 } @v ] ), 'yes', 'float test' );
my @fk = (undef) x 32;
is( annihilator_float_in( $sig, 'left', [ map { $_ * 1.0 } @v ], \@fk ), $n, 'float kernel size' );
my $z = zero_divisor_from_octonions( [ 1, (0) x 6 ], [ 0, 1, (0) x 5 ] );
is( [ $z->[1], $z->[10] ], [ 1, 1 ], 'octonion pair' );
ok( !eval { zero_divisor_from_octonions( [ 1, 1, (0) x 5 ], [ 0, 1, (0) x 5 ] ); 1 },
    'not orthonormal fails' );
done_testing;

1;
