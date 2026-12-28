<?php

declare(strict_types=1);

// The error values: kind, field, argument position and the numbers of the C error detail.
require __DIR__ . '/check.php';

use RiceMath\Algebras\Algebras as A;
use RiceMath\Algebras\AlgebrasException;
use RiceMath\Algebras\ErrorKind;

function caught(callable $f): ?AlgebrasException
{
    try {
        $f();
    } catch (AlgebrasException $e) {
        return $e;
    }
    return null;
}

$e = caught(static fn () => A::inverse([-1, -1], [0.0, 0.0, 0.0, 0.0]));
Check::that($e !== null && $e->kind === ErrorKind::NoValue, 'the inverse of zero is NoValue');

$e = caught(static fn () => A::mul([-1, -1], [1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 4.0]));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput, 'a wrong length is InvalidInput');
Check::that($e !== null && $e->field === 'a', 'the field is a, got ' . ($e?->field ?? 'none'));
Check::that($e !== null && $e->reason !== '', 'the reason is filled');
Check::that($e !== null && $e->argumentPosition !== null, 'the argument position is filled');

$e = caught(static fn () => A::mul([-1, -1], [NAN, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput, 'NaN is InvalidInput');

// The package checks a fixed length before the call: no read outside the buffer.
$e = caught(static fn () => A::cross7([1.0, 2.0], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'u', 'cross7 checks the length');
$e = caught(static fn () => A::isZeroDivisorIn([-1, -1, -1, -1], 'up', array_fill(0, 16, 1)));
Check::that($e !== null && $e->field === 'side', 'a wrong side is refused');
$e = caught(static fn () => A::mul([-1, -1], ['x', 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]));
Check::that($e !== null && $e->field === 'a', 'a text value is refused');
Check::that(A::errorKind(2) === ErrorKind::NoValue->value, 'errorKind');
Check::finish('errors');
