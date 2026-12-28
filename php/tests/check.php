<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Each test ends with Check::finish().
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    fwrite(STDERR, "PHP diagnostic: $msg in $file:$line\n");
    exit(1);
});
require_once dirname(__DIR__) . '/src/Algebras.php';
require_once dirname(__DIR__) . '/src/AlgebrasException.php';
require_once dirname(__DIR__) . '/src/ErrorKind.php';
require_once dirname(__DIR__) . '/src/Outputs.php';
require_once dirname(__DIR__) . '/src/Runtime.php';

final class Check
{
    public static int $failures = 0;

    public static function that(bool $ok, string $what): void
    {
        if (!$ok) {
            self::$failures++;
            fwrite(STDERR, "FAIL: $what\n");
        }
    }

    public static function repo(string $path): string
    {
        return dirname(__DIR__, 2) . '/' . $path;
    }

    public static function finish(string $name): void
    {
        if (self::$failures > 0) {
            fwrite(STDERR, "$name: " . self::$failures . " failures\n");
            exit(1);
        }
        echo "$name: ok\n";
    }
}
