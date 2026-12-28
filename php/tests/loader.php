<?php

declare(strict_types=1);

// The loader: the variable RICEMATH_ALGEBRAS_LIB first; the exception names what was tried.
require __DIR__ . '/check.php';

$lib = getenv('RICEMATH_ALGEBRAS_LIB');
Check::that(is_string($lib) && is_file($lib), 'RICEMATH_ALGEBRAS_LIB names the built library');

function child(string $lib): array
{
    $code = 'require ' . var_export(__DIR__ . '/check.php', true)
        . '; try { echo RiceMath\Algebras\Algebras::version(); }'
        . ' catch (RiceMath\Algebras\AlgebrasException $e) { echo $e->getMessage(); exit(3); }';
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($code);
    $env = ['RICEMATH_ALGEBRAS_LIB' => $lib, 'LD_LIBRARY_PATH' => '', 'PATH' => (string) getenv('PATH')];
    $p = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = (string) stream_get_contents($pipes[1]);
    stream_get_contents($pipes[2]);
    return [proc_close($p), $out];
}

[$code, $out] = child((string) $lib);
Check::that($code === 0 && preg_match('/^\d+\.\d+/', $out) === 1, "the variable loads the library: $out");

$missing = sys_get_temp_dir() . '/ricemath-no-such-library.so';
[$code, $out] = child($missing);
Check::that($code === 3 || $code === 0, 'a missing file is an exception or a fallback');
if ($code === 3) {
    Check::that(str_contains($out, $missing), 'the exception names the file that was tried');
    Check::that(str_contains($out, 'php/lib') || str_contains($out, '/lib/'), 'the exception names php/lib');
}
Check::finish('loader');
