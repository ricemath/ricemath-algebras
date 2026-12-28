<?php

declare(strict_types=1);

namespace RiceMath\Algebras;

use FFI;
use FFI\CData;

/** The loader of the C library and the helpers that move arrays across the FFI. */
final class Runtime
{
    private static ?FFI $ffi = null;

    /** Return the FFI object. The library is found in this order: the variable RICEMATH_ALGEBRAS_LIB, php/lib/, the system search. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $cdef = (string) file_get_contents(__DIR__ . '/declarations.h');
        $name = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_algebras_capi.dylib',
            'Windows' => 'ricemath_algebras_capi.dll',
            default => 'libricemath_algebras_capi.so',
        };
        $tried = [];
        $candidates = [];
        $env = getenv('RICEMATH_ALGEBRAS_LIB');
        if ($env !== false && $env !== '') {
            $candidates[] = $env;
        }
        $candidates[] = dirname(__DIR__) . '/lib/' . $name;
        $candidates[] = $name;
        foreach ($candidates as $path) {
            $tried[] = $path;
            if (str_contains($path, '/') && !is_file($path)) {
                continue;
            }
            try {
                self::$ffi = FFI::cdef($cdef, $path);
                return self::$ffi;
            } catch (\FFI\Exception) {
                continue;
            }
        }
        throw new AlgebrasException(
            ErrorKind::InvalidInput,
            'the C library was not found; tried: ' . implode(', ', $tried),
        );
    }

    /** Make a C array from a PHP array; $size is the exact length that is needed, or null. */
    public static function vec(string $type, array $values, string $name, int $pos, ?int $size): CData
    {
        $f = self::ffi();
        if ($size !== null && count($values) !== $size) {
            throw new AlgebrasException(
                ErrorKind::InvalidInput,
                "$name needs $size values, got " . count($values),
                $pos,
                $name,
                'wrong length',
                $size,
                count($values),
            );
        }
        $values = array_values($values);
        $n = max(1, count($values));
        if ($type === 'RmAlgebrasInterval') {
            $c = $f->new("RmAlgebrasInterval[$n]");
            foreach ($values as $i => $pair) {
                $c[$i]->lo = (float) $pair[0];
                $c[$i]->hi = (float) $pair[1];
            }
            return $c;
        }
        $c = $f->new("{$type}[$n]");
        $float = $type === 'double' || $type === 'float';
        foreach ($values as $i => $v) {
            if ($float ? !(is_float($v) || is_int($v)) : !is_int($v)) {
                throw new AlgebrasException(
                    ErrorKind::InvalidInput,
                    "$name has a value of the wrong type",
                    $pos,
                    $name,
                    'wrong type',
                );
            }
            $c[$i] = $float ? (float) $v : $v;
        }
        return $c;
    }

    /** Make a zeroed C buffer of $n items. */
    public static function buf(string $type, int $n): CData
    {
        $n = max(1, $n);
        if ($type === 'int8_t[6]') {
            return self::ffi()->new("int8_t[$n][6]");
        }
        return self::ffi()->new("{$type}[$n]");
    }

    /** Read $n items of a C buffer. An interval is a pair [lo, hi]. */
    public static function read(CData $c, int $n, string $type): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $type === 'RmAlgebrasInterval' ? [$c[$i]->lo, $c[$i]->hi] : $c[$i];
        }
        return $out;
    }

    /** Return the code of a side: "left" is 0 and "right" is 1. */
    public static function side(string $side): int
    {
        return match ($side) {
            'left' => 0,
            'right' => 1,
            default => throw new AlgebrasException(
                ErrorKind::InvalidInput,
                'side must be "left" or "right"',
                null,
                'side',
            ),
        };
    }

    /** Return a PHP string from a C text. */
    public static function text(mixed $c): string
    {
        return $c === null ? '' : (is_string($c) ? $c : FFI::string($c));
    }

    /** Throw the exception of a status code that is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $set = $detail->set;
        $position = ($code >> 8) > 0 ? ($code >> 8) - 1 : null;
        $field = FFI::string(FFI::addr($detail->field[0]));
        $reason = FFI::string(FFI::addr($detail->reason[0]));
        $kind = ErrorKind::fromCode($code);
        throw new AlgebrasException(
            $kind,
            $kind->name . ': ' . trim("$field $reason"),
            $position,
            $field,
            $reason,
            ($set & 1) ? (int) $detail->expected : null,
            ($set & 2) ? (int) $detail->found : null,
            ($set & 4) ? (int) $detail->index : null,
            ($set & 8) ? (float) $detail->expected_value : null,
            ($set & 16) ? (float) $detail->found_value : null,
        );
    }
}
