<?php

declare(strict_types=1);

// Runs the example of php/README.md and compares its output with the output on the page.
require __DIR__ . '/check.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$ok = preg_match('/## Quick start.*?```php\n(.*?)```\n\n```text\n(.*?)```/s', $page, $m) === 1;
Check::that($ok, 'the page has an example and its output');
Check::that(!str_contains($page, '<!-- package: in preparation -->'), 'the page is not in preparation');
Check::that(str_contains($page, 'composer require ricemath/algebras:0.1.2'), 'the page has the Composer install command');
$install = strpos($page, 'composer require ricemath/algebras:0.1.2');
$fallback = strpos($page, 'If the registry does not have this version');
Check::that($install !== false && $fallback !== false && $install < $fallback, 'the install command comes before source steps');
if ($ok) {
    $dir = Check::repo('target/php');
    if (!is_dir($dir)) {
        mkdir($dir, 0777, true);
    }
    $code = str_replace(
        "require __DIR__ . '/vendor/autoload.php';",
        "require '" . dirname(__DIR__) . "/src/autoload.php';",
        $m[1],
    );
    $file = $dir . '/example.php';
    file_put_contents($file, $code);
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
    $out = (string) shell_exec($cmd);
    Check::that($out === $m[2], "the example output differs:\n$out");
    foreach (['ricemath_algebras_capi', 'Packagist'] as $word) {
        Check::that(!preg_match('/is on ' . $word . '/', $page), 'no claim about a package index');
    }
}
Check::finish('page');
