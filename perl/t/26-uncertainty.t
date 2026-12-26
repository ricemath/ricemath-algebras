package main;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Fixture row mapping reads best as a block.
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Algebras
    qw(Signature mul inverse div_right div_left exp ln mul_u norm_u inverse_u div_right_u div_left_u exp_u ln_u std_devs evaluate_u);

my $q = Signature()->QUATERNION;
my $r = Signature()->REAL;
my $s = [ 0.1, 0.1, 0.1, 0.1 ];
my $z = { std_dev => [ 0, 0, 0, 0 ] };

# Given a zero uncertainty, when a function runs, then the value is the plain value and the covariance is 0.
{
    my @o = (0) x 4;
    my @p = (0) x 4;
    my $c = mul_u( $q, [ 1, 2, 3, 4 ], $z, [ 0, 1, 0, 1 ], $z, \@o );
    mul( $q, [ 1, 2, 3, 4 ], [ 0, 1, 0, 1 ], \@p );
    is( \@o, \@p,          'mul_u value is the value of mul' );
    is( $c,  [ (0) x 16 ], 'mul_u covariance is 0' );
    $c = inverse_u( $q, [ 1, 2, 3, 4 ], $z, \@o );
    inverse( $q, [ 1, 2, 3, 4 ], \@p );
    is( \@o,                        \@p, 'inverse_u value is the value of inverse' );
    is( [ grep { $_ != 0 } @{$c} ], [],  'inverse_u covariance is 0' );
}

# Given real numbers, when the uncertainty is propagated, then it is the known derivative rule.
{
    my @o = (0) x 4;
    my $c = mul_u( $r, [3], { std_dev => [0.1] }, [2], { std_dev => [0.2] }, \@o );
    is( $o[0], 6, 'real product value' );
    ok( abs( $c->[0] - ( 4 * 0.01 + 9 * 0.04 ) ) < 1e-15, 'real product variance' );
    $c = inverse_u( $r, [2], { std_dev => [0.1] }, \@o );
    ok( abs( $c->[0] - 0.01 / 16 ) < 1e-15, 'real inverse variance is s^2 / a^4' );
    my ( $n, $v ) = norm_u( $r, [3], { std_dev => [0.1] } );
    is( $n, 9, 'norm value' );
    ok( abs( $v - 36 * 0.01 ) < 1e-12, 'norm variance' );
    $c = exp_u( $r, [1], { std_dev => [0.1] }, \@o );
    ok( abs( $c->[0] - CORE::exp(2) * 0.01 ) < 1e-8, 'exp variance' );
    $c = ln_u( $r, [2], { std_dev => [0.1] }, \@o );
    ok( abs( $c->[0] - 0.01 / 4 ) < 1e-9, 'ln variance' );
}

# Given a quaternion inverse, when the Jacobian is checked by a difference, then the covariance agrees.
{
    my @o = (0) x 4;
    my @p = (0) x 4;
    my @m = (0) x 4;
    my $a = [ 1, 2, 3, 4 ];
    my $c = inverse_u( $q, $a, { std_dev => $s }, \@o );
    my @j;
    for my $k ( 0 .. 3 ) {
        my @ap = @{$a};
        my @am = @{$a};
        $ap[$k] += 1e-5;
        $am[$k] -= 1e-5;
        inverse( $q, \@ap, \@p );
        inverse( $q, \@am, \@m );
        $j[$k] = [ map { ( $p[$_] - $m[$_] ) / 2e-5 } 0 .. 3 ];
    }
    for my $i ( 0 .. 3 ) {
        my $want = 0;
        $want += 0.01 * $j[$_][$i]**2 for 0 .. 3;
        ok( abs( $c->[ $i * 4 + $i ] - $want ) < 1e-10, "inverse_u variance $i" );
    }
}

# Given a diagonal covariance, when it replaces std_dev, then the result is the same.
{
    my @o   = (0) x 4;
    my @p   = (0) x 4;
    my $cov = [
        map {
            my $i = $_;
            map { $_ == $i ? 0.01 : 0 } 0 .. 3
        } 0 .. 3
    ];
    my $x = div_right_u( $q, [ 1, 2, 3, 4 ], { std_dev    => $s },   [ 1, 1, 0, 0 ], $z, \@o );
    my $y = div_right_u( $q, [ 1, 2, 3, 4 ], { covariance => $cov }, [ 1, 1, 0, 0 ], $z, \@p );
    is( $y, $x, 'covariance form equals std_dev form' );
    my @want = (0) x 4;
    div_right( $q, [ 1, 2, 3, 4 ], [ 1, 1, 0, 0 ], \@want );
    is( \@o, \@want, 'div_right_u value' );
    div_left_u( $q, [ 1, 2, 3, 4 ], { std_dev => $s }, [ 1, 1, 0, 0 ], $z, \@o );
    div_left( $q, [ 1, 2, 3, 4 ], [ 1, 1, 0, 0 ], \@want );
    is( \@o,                           \@want,   'div_left_u value' );
    is( std_devs( [ 4, 0, 0, 9 ], 2 ), [ 2, 3 ], 'std_devs takes square roots' );
}

# Given bad uncertainties, when a function runs, then it throws InvalidInput naming std_dev.
for my $bad (
    { std_dev    => [ -1, 0, 0, 0 ] },
    { std_dev    => [0] },
    { std_dev    => [ 'nan' + 0, 0, 0, 0 ] },
    { covariance => [ (0) x 3 ] },
    {}, []
    )
{
    my @o   = (0) x 4;
    my $err = dies { mul_u( $q, [ 1, 0, 0, 0 ], $bad, [ 1, 0, 0, 0 ], $z, \@o ) };
    is( $err->name, 'std_dev', 'bad uncertainty is rejected' );
}
my $err = dies { inverse_u( $q, [ 0, 0, 0, 0 ], $z, [ 0, 0, 0, 0 ] ) };
is( $err->kind, 'NoValue', 'inverse of 0 has no value' );

# Given two independent inputs, when evaluate_u runs x0 * x1, then it equals mul_u.
{
    my $s2 = [ 0.1,  0.2,  0.3, 0.4 ];
    my $t  = [ 0.05, 0.05, 0.1, 0.1 ];
    my @o  = (0) x 4;
    my @p  = (0) x 4;
    my $x  = evaluate_u(
        $q,
        [ 'x0',               'x1', 'mul' ],
        [ [ 1, 2, 3, 4 ],     [ 1, 1, 0, 0 ] ],
        [ { std_dev => $s2 }, { std_dev => $t } ], \@o
    );
    my $y = mul_u( $q, [ 1, 2, 3, 4 ], { std_dev => $s2 }, [ 1, 1, 0, 0 ], { std_dev => $t }, \@p );
    is( \@o, \@p, 'evaluate_u value equals mul_u' );
    for my $i ( 0 .. 15 ) {
        ok( abs( $x->[$i] - $y->[$i] ) <= 1e-12 * ( 1 + abs $y->[$i] ), "cov $i equals mul_u" );
    }
    my @r = (0) x 4;
    my $d = evaluate_u(
        $q,
        [ 'x0',               'x1', 'inv', 'mul' ],
        [ [ 1, 2, 3, 4 ],     [ 1, 1, 0, 0 ] ],
        [ { std_dev => $s2 }, { std_dev => $t } ], \@r
    );
    my @w = (0) x 4;
    my $e = div_right_u(
        $q,
        [ 1, 2, 3, 4 ],
        { std_dev => $s2 },
        [ 1, 1, 0, 0 ],
        { std_dev => $t }, \@w
    );
    ok( abs( $d->[$_] - $e->[$_] ) <= 1e-9 * ( 1 + abs $e->[$_] ), "div cov $_" ) for 0 .. 15;
}

# Given an input used twice on the real line, when x * x runs, then var = (2 x s)^2.
{
    my @o = (0);
    my $c = evaluate_u( Signature()->REAL, [ 'x0', 'x0', 'mul' ],
        [ [3] ], [ { std_dev => [0.5] } ], \@o );
    is( $o[0], 9, 'value' );
    ok( abs( $c->[0] - 9 ) < 1e-12, 'variance (2*3*0.5)^2' );
}

# Given a bad expression or a missing uncertainty, when evaluate_u runs, then it throws InvalidInput.
{
    my @o  = (0) x 4;
    my $e1 = dies { evaluate_u( $q, ['mul'], [ [ 1, 0, 0, 0 ] ], [$z], \@o ) };
    is( $e1->name, 'steps', 'bad expression names steps' );
    my $e2 = dies { evaluate_u( $q, ['x0'], [ [ 1, 0, 0, 0 ] ], [], \@o ) };
    is( $e2->name, 'std_dev', 'missing uncertainty names std_dev' );
}

done_testing;

1;
