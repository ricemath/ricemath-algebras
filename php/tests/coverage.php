<?php

declare(strict_types=1);

// Every function of the C headers has a call in the wrapper, or a line in php/not-in-this-package.tsv.
require __DIR__ . '/check.php';

$names = [];
foreach (['ricemath_algebras.h', 'ricemath_algebras_exact.h', 'ricemath_algebras_octonion.h'] as $h) {
    $text = (string) file_get_contents(Check::repo("capi/include/$h"));
    preg_match_all('/^(?:int32_t|const char \*)\s*rm_algebras_([a-z0-9_]+)\(/m', $text, $m);
    array_push($names, ...$m[1]);
}
Check::that(count($names) > 0, 'the headers have functions');
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') as $file) {
    $source .= file_get_contents($file);
}
$skipped = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
    $cols = explode("\t", $line);
    Check::that(count($cols) === 2 && trim($cols[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $skipped[$cols[0]] = true;
}
$readme = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$wrapped = 0;
foreach ($names as $name) {
    $called = str_contains($source, "rm_algebras_$name(");
    if ($called && isset($skipped[$name])) {
        Check::that(false, "$name has a call and a line in not-in-this-package.tsv");
    } elseif ($called) {
        $wrapped++;
        $method = lcfirst(str_replace('_', '', ucwords((string) preg_replace('/^(cd_|division_)/', '', $name), '_')));
        Check::that(str_contains($readme, "`$method`"), "$name: the page has no line for $method");
    } elseif (isset($skipped[$name])) {
        echo "not in this package: $name (" . 'see not-in-this-package.tsv' . ")\n";
    } else {
        Check::that(false, "$name has no PHP call and no line in not-in-this-package.tsv");
    }
}
foreach (array_keys($skipped) as $name) {
    Check::that(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
}
echo "functions in the headers: " . count($names) . ", with a call: $wrapped\n";
Check::finish('coverage');
