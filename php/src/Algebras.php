<?php
// DO NOT EDIT. Made by tools/gen_php.py from the headers of capi/include.
// One static method for each function of the C library.

declare(strict_types=1);

namespace RiceMath\Algebras;

use FFI;

/** The functions of the C library, one static method each. */
final class Algebras
{
    /** The kind of a return code (`code & 255`). */
    public static function errorKind(int $code): int
    {
        $f = Runtime::ffi();
        return $f->rm_algebras_error_kind($code);
    }

    /** The static name of the kind of a return code; `unknown` for an unknown kind. */
    public static function errorKindName(int $code): string
    {
        $f = Runtime::ffi();
        return Runtime::text($f->rm_algebras_error_kind_name($code));
    }

    /** The version of the library as a text that ends with a 0 byte. */
    public static function version(): string
    {
        $f = Runtime::ffi();
        return Runtime::text($f->rm_algebras_version());
    }

    /** The sign (-1 or 1, unitless) and the index (unitless) of the basis product `e_i e_j` of the signature of `gammas_len` gamma values. */
    public static function basisProduct(array $gammas, int $i, int $j): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $o_out_sign = Runtime::buf('int8_t', 1);
        $o_out_index = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_basis_product($c_gammas, count($gammas), $i, $j, $o_out_sign, $o_out_index, FFI::addr($d)), $d);
        return new Outputs(['out_sign' => $o_out_sign[0], 'out_index' => $o_out_index[0]]);
    }

    /** The product `a b` (unitless) of two elements. */
    public static function mul(array $sig, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_cd_mul($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The conjugate (unitless) of `a`. */
    public static function conj(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_cd_conj($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The inverse (unitless) of `a`. */
    public static function inverse(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_inverse($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The right quotient `a b^-1` (unitless). */
    public static function divRight(array $sig, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_div_right($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The left quotient `b^-1 a` (unitless). */
    public static function divLeft(array $sig, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_div_left($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The commutator `a b - b a` (unitless). */
    public static function commutator(array $sig, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_commutator($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The associator `(a b) c - a (b c)` (unitless). */
    public static function associator(array $sig, array $a, array $b, array $c): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $c_c = Runtime::vec('double', $c, 'c', 3, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_associator($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $c_c, count($c), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The left Moufang defect (unitless). */
    public static function moufangLeft(array $sig, array $x, array $y, array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_x = Runtime::vec('double', $x, 'x', 1, null);
        $c_y = Runtime::vec('double', $y, 'y', 2, null);
        $c_z = Runtime::vec('double', $z, 'z', 3, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_moufang_left($c_sig, count($sig), $c_x, count($x), $c_y, count($y), $c_z, count($z), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The right Moufang defect (unitless). */
    public static function moufangRight(array $sig, array $x, array $y, array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_x = Runtime::vec('double', $x, 'x', 1, null);
        $c_y = Runtime::vec('double', $y, 'y', 2, null);
        $c_z = Runtime::vec('double', $z, 'z', 3, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_moufang_right($c_sig, count($sig), $c_x, count($x), $c_y, count($y), $c_z, count($z), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The middle Moufang defect (unitless). */
    public static function moufangMiddle(array $sig, array $x, array $y, array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_x = Runtime::vec('double', $x, 'x', 1, null);
        $c_y = Runtime::vec('double', $y, 'y', 2, null);
        $c_z = Runtime::vec('double', $z, 'z', 3, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_division_moufang_middle($c_sig, count($sig), $c_x, count($x), $c_y, count($y), $c_z, count($z), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The norm (unitless) of `a`. */
    public static function norm(array $sig, array $a): float
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $o_out = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_cd_norm($c_sig, count($sig), $c_a, count($a), $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** Dual `sin`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualSin(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_sin($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `cos`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualCos(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_cos($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `tan`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualTan(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_tan($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `sinh`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualSinh(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_sinh($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `cosh`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualCosh(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_cosh($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `tanh`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualTanh(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_tanh($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `atan`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualAtan(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_atan($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `sqrt`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualSqrt(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_sqrt($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `powf`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualPowf(array $x, float $p): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_powf($c_x, count($x), $p, $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `asin`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualAsin(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_asin($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `acos`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualAcos(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_acos($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `asinh`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualAsinh(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_asinh($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `acosh`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualAcosh(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_acosh($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `atanh`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualAtanh(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_atanh($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `exp_m1`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualExpM1(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_exp_m1($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Dual `ln_1p`: two coefficients of the value and its seeded derivative; lengths must be 2. */
    public static function dualLn1p(array $x): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('double', $x, 'x', 0, null);
        $n_out = count($x);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_dual_ln_1p($c_x, count($x), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Element exponential (dimensionless); trailing output slots stay intact. */
    public static function exp(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_exp($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Principal element logarithm (dimensionless); trailing output slots stay intact. */
    public static function ln(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_ln($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Real element power (dimensionless); trailing output slots stay intact. */
    public static function powf(array $sig, array $a, float $p): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_powf($c_sig, count($sig), $c_a, count($a), $p, $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Element sine (radians); trailing output slots stay intact. */
    public static function sin(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_sin($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Element cosine (radians); trailing output slots stay intact. */
    public static function cos(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_cos($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Element hyperbolic sine (dimensionless); trailing output slots stay intact. */
    public static function sinh(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_sinh($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Element hyperbolic cosine (dimensionless); trailing output slots stay intact. */
    public static function cosh(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_cosh($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Row-major left multiplication matrix, retaining the units of a. */
    public static function leftMulMatrix(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = $dim*$dim;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_left_mul_matrix($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Row-major right multiplication matrix, retaining the units of a. */
    public static function rightMulMatrix(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = $dim*$dim;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_right_mul_matrix($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Seven-dimensional cross product: u, v and out each hold exactly seven doubles; output units are input-product units. */
    public static function cross7(array $u, array $v): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('double', $u, 'u', 0, 7);
        $c_v = Runtime::vec('double', $v, 'v', 1, 7);
        $n_out = 7;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_cross7($c_u, $c_v, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Tests a nonzero ordered zero-divisor pair exactly; out receives `int32_t` 0 or 1 (dimensionless). */
    public static function isZeroDivisorPair(array $sig, array $a, array $b): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_zero_divisor_pair($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** Tests commutativity of the signature; out receives `int32_t` 0 or 1 (dimensionless). */
    public static function isCommutative(array $sig): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_commutative($c_sig, count($sig), $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** Tests associativity of the signature; out receives `int32_t` 0 or 1 (dimensionless). */
    public static function isAssociative(array $sig): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_associative($c_sig, count($sig), $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** Tests alternativity of the signature; out receives `int32_t` 0 or 1 (dimensionless). */
    public static function isAlternative(array $sig): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_alternative($c_sig, count($sig), $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** Tests flexibility of the signature; out receives `int32_t` 0 or 1 (dimensionless). */
    public static function isFlexible(array $sig): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_flexible($c_sig, count($sig), $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** Tests the composition property of the signature; out receives `int32_t` 0 or 1 (dimensionless). */
    public static function isComposition(array $sig): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_composition($c_sig, count($sig), $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** Hyperbolic polar form `[rho, phi]` (unitless) of `z`; `z` and out hold exactly two doubles. */
    public static function splitPolar(array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_z = Runtime::vec('double', $z, 'z', 0, 2);
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_polar($c_z, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Null-basis coordinates (unitless) of `z`; `z` and out hold exactly two doubles. */
    public static function toNullBasis(array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_z = Runtime::vec('double', $z, 'z', 0, 2);
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_to_null_basis($c_z, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Split-complex number (unitless) of null-basis coordinates `p`; `p` and out hold exactly two doubles. */
    public static function fromNullBasis(array $p): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_p = Runtime::vec('double', $p, 'p', 0, 2);
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_from_null_basis($c_p, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Split-complex square root (unitless) of `z`; `z` and out hold exactly two doubles. */
    public static function splitSqrt(array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_z = Runtime::vec('double', $z, 'z', 0, 2);
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_sqrt($c_z, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Split-complex sine (radians) of `z`; `z` and out hold exactly two doubles. */
    public static function splitSin(array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_z = Runtime::vec('double', $z, 'z', 0, 2);
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_sin($c_z, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Split-complex cosine (radians) of `z`; `z` and out hold exactly two doubles. */
    public static function splitCos(array $z): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_z = Runtime::vec('double', $z, 'z', 0, 2);
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_cos($c_z, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Matrix entries (row-major, unitless) of split quaternion `q`; `q` and out hold exactly four doubles. */
    public static function splitQuaternionToMatrix(array $q): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_quaternion_to_matrix($c_q, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Split quaternion (unitless) of matrix entries `m` (row-major); `m` and out hold exactly four doubles. */
    public static function splitQuaternionFromMatrix(array $m): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('double', $m, 'm', 0, 4);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_quaternion_from_matrix($c_m, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Split-complex number (unitless) from polar `rho` and `phi`; out holds exactly two doubles. */
    public static function splitFromPolar(float $rho, float $phi): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 2;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_from_polar($rho, $phi, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The kind (`int8_t`, unitless) of split quaternion `q`; `q` holds exactly four doubles. */
    public static function splitQuaternionKind(array $q): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $o_out = Runtime::buf('int8_t', 1);
        Runtime::check($f->rm_algebras_split_quaternion_kind($c_q, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** Interval product: contains the product of every pair of elements of a and b (unit: product of the units). */
    public static function intervalMul(array $sig, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('RmAlgebrasInterval', $a, 'a', 1, null);
        $c_b = Runtime::vec('RmAlgebrasInterval', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('RmAlgebrasInterval', $n_out);
        Runtime::check($f->rm_algebras_interval_mul($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'RmAlgebrasInterval');
    }

    /** Interval inverse; NO_VALUE when the norm interval holds 0 (unit: inverse of the unit of a). */
    public static function intervalInverse(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('RmAlgebrasInterval', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('RmAlgebrasInterval', $n_out);
        Runtime::check($f->rm_algebras_interval_inverse($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'RmAlgebrasInterval');
    }

    /** Interval norm (unit: square of the unit of a). */
    public static function intervalNorm(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('RmAlgebrasInterval', $a, 'a', 1, null);
        $o_out = Runtime::buf('RmAlgebrasInterval', 1);
        Runtime::check($f->rm_algebras_interval_norm($c_sig, count($sig), $c_a, count($a), $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** Number of steps (2n - 1) of a bracketing of n factors; n = 0 is INVALID_INPUT. This is the length of the buffer of the three functions below. */
    public static function bracketingLength(int $n): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_bracketing_length($n, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** Checks the steps; *stack is the stack size in elements. A bad step is INVALID_INPUT (field steps). */
    public static function checkExpression(array $steps, int $input_count): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_steps = Runtime::vec('int32_t', $steps, 'steps', 0, null);
        $o_stack = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_check_expression($c_steps, count($steps), $input_count, $o_stack, FFI::addr($d)), $d);
        return $o_stack[0];
    }

    /** Step codes of ((x0 x1) x2) ... ; *written is the step count (2n - 1); a short out is INVALID_INPUT. */
    public static function leftBracketing(int $n): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 2*$n-1;
        $o_out = Runtime::buf('int32_t', $n_out);
        $o_written = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_left_bracketing($n, $o_out, $n_out, $o_written, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'int32_t'), 'written' => $o_written[0]]);
    }

    /** Step codes of x0 (x1 (x2 ...)); same buffer rule. */
    public static function rightBracketing(int $n): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 2*$n-1;
        $o_out = Runtime::buf('int32_t', $n_out);
        $o_written = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_right_bracketing($n, $o_out, $n_out, $o_written, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'int32_t'), 'written' => $o_written[0]]);
    }

    /** Step codes of the balanced bracketing; same buffer rule. */
    public static function balancedBracketing(int $n): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 2*$n-1;
        $o_out = Runtime::buf('int32_t', $n_out);
        $o_written = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_balanced_bracketing($n, $o_out, $n_out, $o_written, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'int32_t'), 'written' => $o_written[0]]);
    }

    /** Number of bracketings of n factors (Catalan number); n = 0 or an overflow of uint64_t is NO_VALUE. */
    public static function bracketingCount(int $n): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('uint64_t', 1);
        Runtime::check($f->rm_algebras_bracketing_count($n, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** Interval conjugate; out holds 2^sig_len intervals. */
    public static function conjInterval(array $sig, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('RmAlgebrasInterval', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('RmAlgebrasInterval', $n_out);
        Runtime::check($f->rm_algebras_conj_interval($c_sig, count($sig), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'RmAlgebrasInterval');
    }

    /** Interval associator (a b) c - a (b c); out holds 2^sig_len intervals. */
    public static function associatorInterval(array $sig, array $a, array $b, array $c): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('RmAlgebrasInterval', $a, 'a', 1, null);
        $c_b = Runtime::vec('RmAlgebrasInterval', $b, 'b', 2, null);
        $c_c = Runtime::vec('RmAlgebrasInterval', $c, 'c', 3, null);
        $n_out = count($a);
        $o_out = Runtime::buf('RmAlgebrasInterval', $n_out);
        Runtime::check($f->rm_algebras_associator_interval($c_sig, count($sig), $c_a, count($a), $c_b, count($b), $c_c, count($c), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'RmAlgebrasInterval');
    }

    /** Evaluates a postfix expression; inputs holds input_count * 2^sig_len intervals; out holds 2^sig_len intervals. NO_VALUE when an inverse has a norm interval that holds 0. */
    public static function evaluateInterval(array $sig, array $steps, array $inputs, int $input_count): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_steps = Runtime::vec('int32_t', $steps, 'steps', 1, null);
        $c_inputs = Runtime::vec('RmAlgebrasInterval', $inputs, 'inputs', 2, null);
        $n_out = $dim;
        $o_out = Runtime::buf('RmAlgebrasInterval', $n_out);
        Runtime::check($f->rm_algebras_evaluate_interval($c_sig, count($sig), $c_steps, count($steps), $c_inputs, count($inputs), $input_count, $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'RmAlgebrasInterval');
    }

    /** Bound over every bracketing of the product of factor_count factors; factors holds factor_count * 2^sig_len intervals; out holds 2^sig_len intervals. */
    public static function productAllOrdersInterval(array $sig, array $factors, int $factor_count): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_factors = Runtime::vec('RmAlgebrasInterval', $factors, 'factors', 1, null);
        $n_out = $dim;
        $o_out = Runtime::buf('RmAlgebrasInterval', $n_out);
        Runtime::check($f->rm_algebras_product_all_orders_interval($c_sig, count($sig), $c_factors, count($factors), $factor_count, $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'RmAlgebrasInterval');
    }

    /** Fast quaternion product; a, b and out hold four doubles each. */
    public static function quaternionMul(array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, null);
        $c_b = Runtime::vec('double', $b, 'b', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_quaternion_mul($c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Fast octonion product; a, b and out hold eight doubles each. */
    public static function octonionMul(array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, null);
        $c_b = Runtime::vec('double', $b, 'b', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_octonion_mul($c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Fast split-octonion product; a, b and out hold eight doubles each. */
    public static function splitOctonionMul(array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, null);
        $c_b = Runtime::vec('double', $b, 'b', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_split_octonion_mul($c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the angle squared. */
    public static function rotate(array $q, array $v): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $c_v = Runtime::vec('double', $v, 'v', 1, 3);
        $n_out = 3;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_rotate($c_q, $c_v, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_rotation_to_matrix. */
    public static function rotationToMatrix(array $q): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $n_out = 9;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_rotation_to_matrix($c_q, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_from_axis_angle. */
    public static function fromAxisAngle(array $axis, float $angle): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_axis = Runtime::vec('double', $axis, 'axis', 0, 3);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_from_axis_angle($c_axis, $angle, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_angle_between. */
    public static function angleBetween(array $a, array $b): float
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, 4);
        $c_b = Runtime::vec('double', $b, 'b', 1, 4);
        $o_out = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_angle_between($c_a, $c_b, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_slerp. */
    public static function slerp(array $a, array $b, float $t): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, 4);
        $c_b = Runtime::vec('double', $b, 'b', 1, 4);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_slerp($c_a, $c_b, $t, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_rotate_u. */
    public static function rotateU(array $q, array $cq, array $v, array $cv): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $c_cq = Runtime::vec('double', $cq, 'cq', 1, 9);
        $c_v = Runtime::vec('double', $v, 'v', 2, 3);
        $c_cv = Runtime::vec('double', $cv, 'cv', 3, 9);
        $n_out = 3;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = 9;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_rotate_u($c_q, $c_cq, $c_v, $c_cv, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** The C function rm_algebras_compose_u. */
    public static function composeU(array $a, array $ca, array $b, array $cb): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, 4);
        $c_ca = Runtime::vec('double', $ca, 'ca', 1, 9);
        $c_b = Runtime::vec('double', $b, 'b', 2, 4);
        $c_cb = Runtime::vec('double', $cb, 'cb', 3, 9);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = 9;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_compose_u($c_a, $c_ca, $c_b, $c_cb, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** The C function rm_algebras_inverse_rotation_u. */
    public static function inverseRotationU(array $q, array $cq): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $c_cq = Runtime::vec('double', $cq, 'cq', 1, 9);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = 9;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_inverse_rotation_u($c_q, $c_cq, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** Conversions: q is (w,x,y,z); matrix is 9 doubles row by row; vector is a rotation vector (length = angle in radians). Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz; other values give INVALID_INPUT. to_euler writes gimbal 1 at gimbal lock, else 0. mean_rotation: quaternions has 4*n doubles, weights n doubles, n at most 64. */
    public static function rotationFromMatrix(array $matrix): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_matrix = Runtime::vec('double', $matrix, 'matrix', 0, 9);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_rotation_from_matrix($c_matrix, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_to_axis_angle. */
    public static function toAxisAngle(array $q): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $n_axis = 3;
        $o_axis = Runtime::buf('double', $n_axis);
        $o_angle = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_to_axis_angle($c_q, $o_axis, $o_angle, FFI::addr($d)), $d);
        return new Outputs(['axis' => Runtime::read($o_axis, $n_axis, 'double'), 'angle' => $o_angle[0]]);
    }

    /** The C function rm_algebras_from_rotation_vector. */
    public static function fromRotationVector(array $vector): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_vector = Runtime::vec('double', $vector, 'vector', 0, 3);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_from_rotation_vector($c_vector, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_to_rotation_vector. */
    public static function toRotationVector(array $q): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $n_out = 3;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_to_rotation_vector($c_q, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_from_euler. */
    public static function fromEuler(array $angles, int $order): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_angles = Runtime::vec('double', $angles, 'angles', 0, 3);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_from_euler($c_angles, $order, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_to_euler. */
    public static function toEuler(array $q, int $order): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_q = Runtime::vec('double', $q, 'q', 0, 4);
        $n_angles = 3;
        $o_angles = Runtime::buf('double', $n_angles);
        $o_gimbal = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_to_euler($c_q, $order, $o_angles, $o_gimbal, FFI::addr($d)), $d);
        return new Outputs(['angles' => Runtime::read($o_angles, $n_angles, 'double'), 'gimbal' => $o_gimbal[0]]);
    }

    /** The C function rm_algebras_mean_rotation. */
    public static function meanRotation(array $quaternions, array $weights, int $n): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_quaternions = Runtime::vec('double', $quaternions, 'quaternions', 0, 4*$n);
        $c_weights = Runtime::vec('double', $weights, 'weights', 1, $n);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_mean_rotation($c_quaternions, $c_weights, $n, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Product with covariance; cov_a, cov_b, cov_out hold dim*dim doubles. */
    public static function mulU(array $sig, array $a, array $cov_a, array $b, array $cov_b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, $dim);
        $c_cov_a = Runtime::vec('double', $cov_a, 'cov_a', 2, $dim*$dim);
        $c_b = Runtime::vec('double', $b, 'b', 3, $dim);
        $c_cov_b = Runtime::vec('double', $cov_b, 'cov_b', 4, $dim*$dim);
        $n_out = $dim;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = $dim*$dim;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_mul_u($c_sig, count($sig), $c_a, $c_cov_a, $c_b, $c_cov_b, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** Right quotient a inverse(b) with covariance; a, b, out hold 2^sig_len doubles; cov_a, cov_b, cov_out hold dim*dim doubles (row by row). */
    public static function divRightU(array $sig, array $a, array $cov_a, array $b, array $cov_b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, $dim);
        $c_cov_a = Runtime::vec('double', $cov_a, 'cov_a', 2, $dim*$dim);
        $c_b = Runtime::vec('double', $b, 'b', 3, $dim);
        $c_cov_b = Runtime::vec('double', $cov_b, 'cov_b', 4, $dim*$dim);
        $n_out = $dim;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = $dim*$dim;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_div_right_u($c_sig, count($sig), $c_a, $c_cov_a, $c_b, $c_cov_b, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** Left quotient inverse(b) a with covariance; same buffer rule. */
    public static function divLeftU(array $sig, array $a, array $cov_a, array $b, array $cov_b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, $dim);
        $c_cov_a = Runtime::vec('double', $cov_a, 'cov_a', 2, $dim*$dim);
        $c_b = Runtime::vec('double', $b, 'b', 3, $dim);
        $c_cov_b = Runtime::vec('double', $cov_b, 'cov_b', 4, $dim*$dim);
        $n_out = $dim;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = $dim*$dim;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_div_left_u($c_sig, count($sig), $c_a, $c_cov_a, $c_b, $c_cov_b, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** Evaluates a postfix expression (step codes as above) with covariance. inputs holds input_count * dim doubles and covs holds input_count * dim * dim doubles, one input after the other; out holds dim doubles and cov_out dim * dim. */
    public static function evaluateU(array $sig, array $steps, array $inputs, array $covs, int $input_count): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_steps = Runtime::vec('int32_t', $steps, 'steps', 1, null);
        $c_inputs = Runtime::vec('double', $inputs, 'inputs', 2, $input_count*$dim);
        $c_covs = Runtime::vec('double', $covs, 'covs', 3, $input_count*$dim*$dim);
        $n_out = $dim;
        $o_out = Runtime::buf('double', $n_out);
        $n_cov_out = $dim*$dim;
        $o_cov_out = Runtime::buf('double', $n_cov_out);
        Runtime::check($f->rm_algebras_evaluate_u($c_sig, count($sig), $c_steps, count($steps), $c_inputs, $c_covs, $input_count, $o_out, $o_cov_out, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double'), 'cov_out' => Runtime::read($o_cov_out, $n_cov_out, 'double')]);
    }

    /** Octonion table product; table 0 doubling, 1 cycling; i, j in 0..7. */
    public static function octonionTableProduct(int $table, int $i, int $j): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_sign = Runtime::buf('int8_t', 1);
        $o_index = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_octonion_table_product($table, $i, $j, $o_sign, $o_index, FFI::addr($d)), $d);
        return new Outputs(['sign' => $o_sign[0], 'index' => $o_index[0]]);
    }

    /** Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N = 2..4096, gammas in {-1, +1}). */
    public static function largeWorkLen(int $n): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_large_work_len($n, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_mul_large. */
    public static function mulLarge(array $gammas, array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        $n_work = self::largeWorkLen(count($a))+1;
        $o_work = Runtime::buf('double', $n_work);
        Runtime::check($f->rm_algebras_mul_large($c_gammas, count($gammas), $c_a, count($a), $c_b, count($b), $o_out, $n_out, $o_work, $n_work, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double')]);
    }

    /** The C function rm_algebras_mul_large_f32. */
    public static function mulLargeF32(array $gammas, array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('float', $a, 'a', 1, null);
        $c_b = Runtime::vec('float', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('float', $n_out);
        $n_work = self::largeWorkLen(count($a))+1;
        $o_work = Runtime::buf('float', $n_work);
        Runtime::check($f->rm_algebras_mul_large_f32($c_gammas, count($gammas), $c_a, count($a), $c_b, count($b), $o_out, $n_out, $o_work, $n_work, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'float')]);
    }

    /** The C function rm_algebras_mul_large_fast. */
    public static function mulLargeFast(array $gammas, array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        $n_work = self::largeWorkLen(count($a))+1;
        $o_work = Runtime::buf('double', $n_work);
        Runtime::check($f->rm_algebras_mul_large_fast($c_gammas, count($gammas), $c_a, count($a), $c_b, count($b), $o_out, $n_out, $o_work, $n_work, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'double')]);
    }

    /** The C function rm_algebras_mul_large_fast_f32. */
    public static function mulLargeFastF32(array $gammas, array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('float', $a, 'a', 1, null);
        $c_b = Runtime::vec('float', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('float', $n_out);
        $n_work = self::largeWorkLen(count($a))+1;
        $o_work = Runtime::buf('float', $n_work);
        Runtime::check($f->rm_algebras_mul_large_fast_f32($c_gammas, count($gammas), $c_a, count($a), $c_b, count($b), $o_out, $n_out, $o_work, $n_work, FFI::addr($d)), $d);
        return new Outputs(['out' => Runtime::read($o_out, $n_out, 'float')]);
    }

    /** The C function rm_algebras_mul_large_direct. */
    public static function mulLargeDirect(array $gammas, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $c_b = Runtime::vec('double', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_mul_large_direct($c_gammas, count($gammas), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_mul_large_direct_f32. */
    public static function mulLargeDirectF32(array $gammas, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('float', $a, 'a', 1, null);
        $c_b = Runtime::vec('float', $b, 'b', 2, null);
        $n_out = count($a);
        $o_out = Runtime::buf('float', $n_out);
        Runtime::check($f->rm_algebras_mul_large_direct_f32($c_gammas, count($gammas), $c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'float');
    }

    /** The C function rm_algebras_conj_large. */
    public static function conjLarge(array $gammas, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_conj_large($c_gammas, count($gammas), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_conj_large_f32. */
    public static function conjLargeF32(array $gammas, array $a): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('float', $a, 'a', 1, null);
        $n_out = count($a);
        $o_out = Runtime::buf('float', $n_out);
        Runtime::check($f->rm_algebras_conj_large_f32($c_gammas, count($gammas), $c_a, count($a), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'float');
    }

    /** The C function rm_algebras_norm_large. */
    public static function normLarge(array $gammas, array $a): float
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('double', $a, 'a', 1, null);
        $o_out = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_norm_large($c_gammas, count($gammas), $c_a, count($a), $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_norm_large_f32. */
    public static function normLargeF32(array $gammas, array $a): float
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $c_a = Runtime::vec('float', $a, 'a', 1, null);
        $o_out = Runtime::buf('float', 1);
        Runtime::check($f->rm_algebras_norm_large_f32($c_gammas, count($gammas), $c_a, count($a), $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_large_fast_multiplication_count. */
    public static function largeFastMultiplicationCount(array $gammas): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $o_out = Runtime::buf('uint64_t', 1);
        Runtime::check($f->rm_algebras_large_fast_multiplication_count($c_gammas, count($gammas), $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_large_multiplication_count. */
    public static function largeMultiplicationCount(array $gammas): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($gammas);
        $c_gammas = Runtime::vec('int8_t', $gammas, 'gammas', 0, null);
        $o_out = Runtime::buf('uint64_t', 1);
        Runtime::check($f->rm_algebras_large_multiplication_count($c_gammas, count($gammas), $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_is_hurwitz. */
    public static function isHurwitz(array $x): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('int64_t', $x, 'x', 0, 4);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_hurwitz($c_x, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_is_integral_octonion. */
    public static function isIntegralOctonion(int $order, array $x): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_x = Runtime::vec('int64_t', $x, 'x', 1, 8);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_integral_octonion($order, $c_x, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_hurwitz_mul. */
    public static function hurwitzMul(array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 0, 4);
        $c_b = Runtime::vec('int64_t', $b, 'b', 1, 4);
        $n_out = 4;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_hurwitz_mul($c_a, $c_b, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_hurwitz_norm. */
    public static function hurwitzNorm(array $a): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 0, 4);
        $o_out = Runtime::buf('int64_t', 1);
        Runtime::check($f->rm_algebras_hurwitz_norm($c_a, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_integral_octonion_mul. */
    public static function integralOctonionMul(int $order, array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 1, 8);
        $c_b = Runtime::vec('int64_t', $b, 'b', 2, 8);
        $n_out = 8;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_integral_octonion_mul($order, $c_a, $c_b, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_octonion_norm. */
    public static function octonionNorm(int $order, array $a): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 1, 8);
        $o_out = Runtime::buf('int64_t', 1);
        Runtime::check($f->rm_algebras_octonion_norm($order, $c_a, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_hurwitz_count. */
    public static function hurwitzCount(int $n): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('uint64_t', 1);
        Runtime::check($f->rm_algebras_hurwitz_count($n, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_octonion_count. */
    public static function octonionCount(int $n): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('uint64_t', 1);
        Runtime::check($f->rm_algebras_octonion_count($n, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_hurwitz_unit. */
    public static function hurwitzUnit(int $index): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 4;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_hurwitz_unit($index, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_octonion_unit. */
    public static function octonionUnit(int $order, int $index): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 8;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_octonion_unit($order, $index, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_hurwitz_nearest. */
    public static function hurwitzNearest(array $p): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_p = Runtime::vec('double', $p, 'p', 0, 4);
        $n_out = 4;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_hurwitz_nearest($c_p, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_hurwitz_nearest_exact. */
    public static function hurwitzNearestExact(array $num, array $den): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_num = Runtime::vec('int64_t', $num, 'num', 0, 4);
        $c_den = Runtime::vec('int64_t', $den, 'den', 1, 4);
        $n_out = 4;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_hurwitz_nearest_exact($c_num, $c_den, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_octonion_nearest. */
    public static function octonionNearest(int $order, array $p): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_p = Runtime::vec('double', $p, 'p', 1, 8);
        $n_out = 8;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_octonion_nearest($order, $c_p, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_octonion_nearest_exact. */
    public static function octonionNearestExact(int $order, array $num, array $den): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_num = Runtime::vec('int64_t', $num, 'num', 1, 8);
        $c_den = Runtime::vec('int64_t', $den, 'den', 2, 8);
        $n_out = 8;
        $o_out = Runtime::buf('int64_t', $n_out);
        Runtime::check($f->rm_algebras_octonion_nearest_exact($order, $c_num, $c_den, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'int64_t');
    }

    /** The C function rm_algebras_hurwitz_div_rem_right. */
    public static function hurwitzDivRemRight(array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 0, 4);
        $c_b = Runtime::vec('int64_t', $b, 'b', 1, 4);
        $n_quotient = 4;
        $o_quotient = Runtime::buf('int64_t', $n_quotient);
        $n_remainder = 4;
        $o_remainder = Runtime::buf('int64_t', $n_remainder);
        Runtime::check($f->rm_algebras_hurwitz_div_rem_right($c_a, $c_b, $o_quotient, $o_remainder, FFI::addr($d)), $d);
        return new Outputs(['quotient' => Runtime::read($o_quotient, $n_quotient, 'int64_t'), 'remainder' => Runtime::read($o_remainder, $n_remainder, 'int64_t')]);
    }

    /** The C function rm_algebras_hurwitz_div_rem_left. */
    public static function hurwitzDivRemLeft(array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 0, 4);
        $c_b = Runtime::vec('int64_t', $b, 'b', 1, 4);
        $n_quotient = 4;
        $o_quotient = Runtime::buf('int64_t', $n_quotient);
        $n_remainder = 4;
        $o_remainder = Runtime::buf('int64_t', $n_remainder);
        Runtime::check($f->rm_algebras_hurwitz_div_rem_left($c_a, $c_b, $o_quotient, $o_remainder, FFI::addr($d)), $d);
        return new Outputs(['quotient' => Runtime::read($o_quotient, $n_quotient, 'int64_t'), 'remainder' => Runtime::read($o_remainder, $n_remainder, 'int64_t')]);
    }

    /** The C function rm_algebras_octonion_div_rem_right. */
    public static function octonionDivRemRight(int $order, array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 1, 8);
        $c_b = Runtime::vec('int64_t', $b, 'b', 2, 8);
        $n_quotient = 8;
        $o_quotient = Runtime::buf('int64_t', $n_quotient);
        $n_remainder = 8;
        $o_remainder = Runtime::buf('int64_t', $n_remainder);
        Runtime::check($f->rm_algebras_octonion_div_rem_right($order, $c_a, $c_b, $o_quotient, $o_remainder, FFI::addr($d)), $d);
        return new Outputs(['quotient' => Runtime::read($o_quotient, $n_quotient, 'int64_t'), 'remainder' => Runtime::read($o_remainder, $n_remainder, 'int64_t')]);
    }

    /** The C function rm_algebras_octonion_div_rem_left. */
    public static function octonionDivRemLeft(int $order, array $a, array $b): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 1, 8);
        $c_b = Runtime::vec('int64_t', $b, 'b', 2, 8);
        $n_quotient = 8;
        $o_quotient = Runtime::buf('int64_t', $n_quotient);
        $n_remainder = 8;
        $o_remainder = Runtime::buf('int64_t', $n_remainder);
        Runtime::check($f->rm_algebras_octonion_div_rem_left($order, $c_a, $c_b, $o_quotient, $o_remainder, FFI::addr($d)), $d);
        return new Outputs(['quotient' => Runtime::read($o_quotient, $n_quotient, 'int64_t'), 'remainder' => Runtime::read($o_remainder, $n_remainder, 'int64_t')]);
    }

    /** Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zero_divisor_work_len entries. */
    public static function zeroDivisorWorkLen(int $levels): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_zero_divisor_work_len($levels, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_is_zero_divisor_in. */
    public static function isZeroDivisorIn(array $sig, string $side, array $v): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_v = Runtime::vec('int64_t', $v, 'v', 2, null);
        $n_work = self::zeroDivisorWorkLen(count($sig))+1;
        $o_work = Runtime::buf('int64_t', $n_work);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_zero_divisor_in($c_sig, count($sig), Runtime::side($side), $c_v, count($v), $o_work, $n_work, $o_out, FFI::addr($d)), $d);
        return new Outputs(['out' => $o_out[0] !== 0]);
    }

    /** The C function rm_algebras_is_zero_divisor_float_in. */
    public static function isZeroDivisorFloatIn(array $sig, string $side, array $v): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $dim = 1 << count($sig);
        $c_sig = Runtime::vec('int8_t', $sig, 'sig', 0, null);
        $c_v = Runtime::vec('double', $v, 'v', 2, null);
        $n_work = self::zeroDivisorWorkLen(count($sig))+1;
        $o_work = Runtime::buf('double', $n_work);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_zero_divisor_float_in($c_sig, count($sig), Runtime::side($side), $c_v, count($v), $o_work, $n_work, $o_out, FFI::addr($d)), $d);
        return new Outputs(['out' => $o_out[0] !== 0]);
    }

    /** The C function rm_algebras_two_term_zero_divisor_count. */
    public static function twoTermZeroDivisorCount(int $levels): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out_elements = Runtime::buf('size_t', 1);
        $o_out_planes = Runtime::buf('size_t', 1);
        Runtime::check($f->rm_algebras_two_term_zero_divisor_count($levels, $o_out_elements, $o_out_planes, FFI::addr($d)), $d);
        return new Outputs(['out_elements' => $o_out_elements[0], 'out_planes' => $o_out_planes[0]]);
    }

    /** The C function rm_algebras_annihilator_angles. */
    public static function annihilatorAngles(array $v, array $u): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_v = Runtime::vec('double', $v, 'v', 0, null);
        $c_u = Runtime::vec('double', $u, 'u', 1, null);
        $n_out = 4;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_annihilator_angles($c_v, count($v), $c_u, count($u), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_zero_divisor_from_octonions. */
    public static function zeroDivisorFromOctonions(array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, null);
        $c_b = Runtime::vec('double', $b, 'b', 1, null);
        $n_out = 16;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_zero_divisor_from_octonions($c_a, count($a), $c_b, count($b), $o_out, $n_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** Octonion symmetries; the _i64 functions are exact. */
    public static function derivationMatrix(array $a, array $b): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('double', $a, 'a', 0, 8);
        $c_b = Runtime::vec('double', $b, 'b', 1, 8);
        $n_out = 64;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_derivation_matrix($c_a, $c_b, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_is_derivation. */
    public static function isDerivation(array $m): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('double', $m, 'm', 0, 64);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_derivation($c_m, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_is_automorphism. */
    public static function isAutomorphism(array $m): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('double', $m, 'm', 0, 64);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_automorphism($c_m, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_derivation_basis. */
    public static function derivationBasis(): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $n_out = 896;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_derivation_basis($o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_automorphism_from_triple. */
    public static function automorphismFromTriple(array $u): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('double', $u, 'u', 0, 24);
        $n_out = 64;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_automorphism_from_triple($c_u, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_triality_matrices. */
    public static function trialityMatrices(array $u): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('double', $u, 'u', 0, 24);
        $n_out = 192;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_triality_matrices($c_u, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_triality_identity_holds. */
    public static function trialityIdentityHolds(array $u, array $x, array $y): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('double', $u, 'u', 0, 24);
        $c_x = Runtime::vec('double', $x, 'x', 1, 8);
        $c_y = Runtime::vec('double', $y, 'y', 2, 8);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_triality_identity_holds($c_u, $c_x, $c_y, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_derivation_matrix_i64. */
    public static function derivationMatrixI64(array $a, array $b): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_a = Runtime::vec('int64_t', $a, 'a', 0, null);
        $c_b = Runtime::vec('int64_t', $b, 'b', 1, null);
        $o_out = Runtime::buf('int64_t', 1);
        Runtime::check($f->rm_algebras_derivation_matrix_i64($c_a, $c_b, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_is_derivation_i64. */
    public static function isDerivationI64(array $m): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('int64_t', $m, 'm', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_derivation_i64($c_m, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_is_automorphism_i64. */
    public static function isAutomorphismI64(array $m): bool
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('int64_t', $m, 'm', 0, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_is_automorphism_i64($c_m, $o_out, FFI::addr($d)), $d);
        return $o_out[0] !== 0;
    }

    /** The C function rm_algebras_derivation_basis_i64. */
    public static function derivationBasisI64(): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $o_out = Runtime::buf('int64_t', 1);
        Runtime::check($f->rm_algebras_derivation_basis_i64($o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_automorphism_from_triple_i64. */
    public static function automorphismFromTripleI64(array $u): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('int64_t', $u, 'u', 0, null);
        $o_out = Runtime::buf('int64_t', 1);
        Runtime::check($f->rm_algebras_automorphism_from_triple_i64($c_u, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_triality_matrices_i64. */
    public static function trialityMatricesI64(array $u): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('int64_t', $u, 'u', 0, null);
        $o_out = Runtime::buf('int64_t', 1);
        Runtime::check($f->rm_algebras_triality_matrices_i64($c_u, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_triality_identity_holds_i64. */
    public static function trialityIdentityHoldsI64(array $u, array $x, array $y): int
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('int64_t', $u, 'u', 0, null);
        $c_x = Runtime::vec('int64_t', $x, 'x', 1, null);
        $c_y = Runtime::vec('int64_t', $y, 'y', 2, null);
        $o_out = Runtime::buf('int32_t', 1);
        Runtime::check($f->rm_algebras_triality_identity_holds_i64($c_u, $c_x, $c_y, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_derivation_defect. */
    public static function derivationDefect(array $m): float
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('double', $m, 'm', 0, 64);
        $o_out = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_derivation_defect($c_m, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_automorphism_defect. */
    public static function automorphismDefect(array $m): float
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_m = Runtime::vec('double', $m, 'm', 0, 64);
        $o_out = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_automorphism_defect($c_m, $o_out, FFI::addr($d)), $d);
        return $o_out[0];
    }

    /** The C function rm_algebras_automorphism_from_triple_float. */
    public static function automorphismFromTripleFloat(array $u, float $tol): array
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_u = Runtime::vec('double', $u, 'u', 0, 24);
        $n_out = 64;
        $o_out = Runtime::buf('double', $n_out);
        Runtime::check($f->rm_algebras_automorphism_from_triple_float($c_u, $tol, $o_out, FFI::addr($d)), $d);
        return Runtime::read($o_out, $n_out, 'double');
    }

    /** The C function rm_algebras_exp_derivation. */
    public static function expDerivation(array $d): Outputs
    {
        $f = Runtime::ffi();
        $d = $f->new('RmAlgebrasErrorDetail');
        $c_d = Runtime::vec('double', $d, 'd', 0, 64);
        $n_out_m = 64;
        $o_out_m = Runtime::buf('double', $n_out_m);
        $o_out_defect = Runtime::buf('double', 1);
        Runtime::check($f->rm_algebras_exp_derivation($c_d, $o_out_m, $o_out_defect, FFI::addr($d)), $d);
        return new Outputs(['out_m' => Runtime::read($o_out_m, $n_out_m, 'double'), 'out_defect' => $o_out_defect[0]]);
    }
}
