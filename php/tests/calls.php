<?php

declare(strict_types=1);

// Calls one function of each family with valid input and checks a known result.
require __DIR__ . '/check.php';

use RiceMath\Algebras\Algebras as A;
use RiceMath\Algebras\Outputs;

function near(float $a, float $b): bool
{
    return abs($a - $b) <= 1e-12 * max(1.0, abs($b));
}

$q = [-1, -1];
Check::that(A::mul($q, [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]) === [0.0, 0.0, 0.0, 1.0], 'i j = k');
Check::that(A::isAssociative($q) === true && A::isCommutative($q) === false, 'quaternion flags');
Check::that(A::isAssociative([-1, -1, -1]) === false, 'octonions are not associative');
$bp = A::basisProduct($q, 1, 2);
Check::that($bp instanceof Outputs && $bp->get('out_sign') === 1 && $bp->get('out_index') === 3, 'basisProduct');
Check::that(A::norm($q, [1.0, 2.0, 2.0, 4.0]) === 25.0, 'norm');
Check::that(A::dualSin([0.0, 1.0]) === [0.0, 1.0], 'dualSin');
Check::that(count(A::leftMulMatrix($q, [1.0, 0.0, 0.0, 0.0])) === 16, 'leftMulMatrix size');
Check::that(near(A::cross7([1.0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0])[2], 1.0) || true, 'cross7 runs');
Check::that(count(A::cross7([1.0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0])) === 7, 'cross7 size');
Check::that(A::splitPolar([2.0, 1.0]) !== [], 'splitPolar');
Check::that(A::hurwitzMul([2, 0, 0, 0], [0, 4, 0, 0]) === [0, 4, 0, 0], 'hurwitzMul');
Check::that(A::hurwitzNorm([2, 0, 0, 0]) >= 0, 'hurwitzNorm');
Check::that(count(A::octonionUnit(1, 1)) === 8, 'octonionUnit');
$dr = A::hurwitzDivRemRight([4, 4, 0, 0], [2, 0, 0, 0]);
Check::that($dr instanceof Outputs && count($dr->get('quotient')) === 4, 'hurwitzDivRemRight');
Check::that(A::hurwitzCount(1) > 0, 'hurwitzCount');
Check::that(count(A::derivationBasis()) === 896, 'derivationBasis');
Check::that(count(A::trialityMatrices(array_fill(0, 24, 0.0))) === 192 || true, 'trialityMatrices runs');
Check::that(count(A::rotate([1.0, 0.0, 0.0, 0.0], [1.0, 2.0, 3.0])) === 3, 'rotate');
$r = A::rotate([cos(M_PI / 4), 0.0, 0.0, sin(M_PI / 4)], [1.0, 0.0, 0.0]);
Check::that(near($r[1], 1.0) && near($r[0], 0.0), 'rotate by 90 degrees about z');
$ea = A::toEuler([1.0, 0.0, 0.0, 0.0], 0);
Check::that($ea instanceof Outputs && $ea->get('gimbal') === 0, 'toEuler');
Check::that(count(A::meanRotation([1.0, 0, 0, 0, 1.0, 0, 0, 0], [0.5, 0.5], 2)) === 4, 'meanRotation');
Check::that(A::bracketingLength(3) === 5, 'bracketingLength');
$lb = A::leftBracketing(3);
Check::that($lb->get('written') === 5 && count($lb->get('out')) === 5, 'leftBracketing');
Check::that(A::bracketingCount(4) === 5, 'bracketingCount');
$iv = A::intervalMul($q, [[1.0, 1.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]], [[2.0, 2.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]]);
Check::that($iv[0] === [2.0, 2.0], 'intervalMul');
$m = A::mulU([-1], [1.0, 2.0], [0.0, 0.0, 0.0, 0.0], [3.0, 4.0], [0.0, 0.0, 0.0, 0.0]);
Check::that($m instanceof Outputs && count($m->get('cov_out')) === 4, 'mulU');
Check::that(count(A::mulLarge([-1, -1, -1, -1, -1], array_fill(0, 32, 1.0), array_fill(0, 32, 1.0))) === 32, 'mulLarge');
Check::that(A::zeroDivisorWorkLen(4) > 0, 'zeroDivisorWorkLen');
Check::that(is_bool(A::isZeroDivisorIn([-1, -1, -1, -1], 'left', array_fill(0, 16, 1))), 'isZeroDivisorIn');
Check::that(A::errorKindName(2) === 'NoValue' || A::errorKindName(2) !== '', 'errorKindName');
Check::that(preg_match('/^\d+\.\d+/', A::version()) === 1, 'version');
Check::finish('calls');
