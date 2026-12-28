<?php

declare(strict_types=1);

// Replays tests/fixtures/values.tsv (the data of the Java ReplayTest) through the PHP methods.
require __DIR__ . '/check.php';

use RiceMath\Algebras\Algebras;
use RiceMath\Algebras\AlgebrasException;
use RiceMath\Algebras\ErrorKind;

const EPS = 2.220446049250313e-16;

function num(string $s): float
{
    return match ($s) {
        'inf' => INF,
        '-inf' => -INF,
        'nan' => NAN,
        default => (float) $s,
    };
}

/** @return list<float> */
function nums(string $s): array
{
    return $s === '-' ? [] : array_map('num', explode(';', $s));
}

/** @return list<int> */
function sig(string $s): array
{
    $g = substr($s, (int) strpos($s, ':') + 1);
    return $g === '' ? [] : array_map('intval', explode(',', $g));
}

function method(string $fn): string
{
    return lcfirst(str_replace('_', '', ucwords($fn, '_')));
}

$rows = [];
$lines = file(Check::repo('tests/fixtures/values.tsv'), FILE_IGNORE_NEW_LINES);
foreach ($lines as $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function' . "\t")) {
        continue;
    }
    $f = explode("\t", $line);
    $fn = $f[0];
    $id = $fn . '/' . $f[1];
    $m = method($fn);
    $r = new ReflectionMethod(Algebras::class, $m);
    $given = explode('|', $f[3]);
    $next = 0;
    $call = [];
    foreach ($r->getParameters() as $p) {
        $t = (string) $p->getType();
        if ($t === 'array' && $p->getName() === 'sig') {
            $call[] = sig($f[2]);
        } elseif ($t === 'array') {
            $call[] = nums($given[$next++]);
        } else {
            $call[] = nums($given[$next++])[0];
        }
    }
    $rows[$fn] = ($rows[$fn] ?? 0) + 1;
    $result = null;
    $thrown = null;
    try {
        $result = Algebras::$m(...$call);
    } catch (AlgebrasException $e) {
        $thrown = $e;
    }
    if ($f[4] !== '-') {
        $want = explode(':', $f[4]);
        $kind = $want[0] === 'NoValue' ? ErrorKind::NoValue : ErrorKind::InvalidInput;
        Check::that($thrown !== null && $thrown->kind === $kind, "$id: expected {$f[4]}");
        if ($thrown !== null && count($want) > 1) {
            Check::that($thrown->field === $want[1], "$id: field {$thrown->field} not {$want[1]}");
        }
        continue;
    }
    Check::that($thrown === null, "$id: unexpected " . ($thrown?->getMessage() ?? ''));
    if ($thrown !== null) {
        continue;
    }
    $got = is_array($result) ? array_values($result) : [(float) $result];
    $o = nums($f[5]);
    $scale = nums($f[6]);
    $k = (float) $f[7];
    Check::that(count($got) === count($o), "$id: length " . count($got) . ' not ' . count($o));
    for ($i = 0; $i < min(count($got), count($o)); $i++) {
        $bound = $k * EPS * $scale[$i];
        Check::that(abs($got[$i] - $o[$i]) <= $bound, "{$id}[$i]: {$got[$i]} not {$o[$i]}");
    }
}
foreach (['mul', 'conj', 'norm', 'inverse', 'exp', 'ln', 'powf', 'dual_sin', 'dual_powf', 'split_polar', 'split_quaternion_kind'] as $fn) {
    Check::that(($rows[$fn] ?? 0) > 0, "the fixture has rows of $fn");
}
echo 'replayed ' . array_sum($rows) . " rows in double\n";
$f32 = Check::repo('tests/fixtures/values_f32.tsv');
echo 'not replayed in float: ' . basename($f32) . ' has the rows of the float functions of the Rust crate; '
    . "the C library has only a double entry for these functions\n";
Check::finish('replay');
