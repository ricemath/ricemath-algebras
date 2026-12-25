using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

/// <summary>An exact fraction with 128-bit signed parts, as the C library holds it.</summary>
/// <param name="Num">The numerator.</param>
/// <param name="Den">The denominator (not 0).</param>
public readonly record struct Ratio(Int128 Num, Int128 Den);

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_algebras_associator_exact")]
    internal static unsafe partial int AssociatorExact(sbyte* sig, nuint sig_len, void* a, nuint a_len, void* b, nuint b_len, void* c, nuint c_len, void* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_inverse_exact")]
    internal static unsafe partial int InverseExact(sbyte* sig, nuint sig_len, void* a, nuint a_len, void* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_div_right_exact")]
    internal static unsafe partial int DivRightExact(sbyte* sig, nuint sig_len, void* a, nuint a_len, void* b, nuint b_len, void* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_div_left_exact")]
    internal static unsafe partial int DivLeftExact(sbyte* sig, nuint sig_len, void* a, nuint a_len, void* b, nuint b_len, void* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_zero_divisor_quartic")]
    internal static unsafe partial int ZeroDivisorQuartic(void* v, nuint v_len, void* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_left_determinant")]
    internal static unsafe partial int LeftDeterminant(void* v, nuint v_len, void* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_div_right_u")]
    internal static unsafe partial int DivRightU(sbyte* sig, nuint sig_len, double* a, double* cov_a, double* b, double* cov_b, double* output, double* cov_out, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_div_left_u")]
    internal static unsafe partial int DivLeftU(sbyte* sig, nuint sig_len, double* a, double* cov_a, double* b, double* cov_b, double* output, double* cov_out, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_evaluate_u")]
    internal static unsafe partial int EvaluateU(sbyte* sig, nuint sig_len, int* steps, nuint steps_len, double* inputs, double* covs, nuint input_count, double* output, double* cov_out, Detail* detail);
}

/// <summary>A value and its covariance.</summary>
/// <param name="Value">The value: 2^n numbers.</param>
/// <param name="Covariance">The covariance: 4^n numbers, row by row.</param>
public sealed record ValueWithCovariance(double[] Value, double[] Covariance);

/// <summary>Exact division, the sedenion determinant and the uncertain quotient.</summary>
public static unsafe partial class Algebras
{
    // A buffer of fractions aligned to 16 bytes, as the C library needs for 128-bit parts.
    private static void* RatioBuffer(int count)
    {
        return NativeMemory.AlignedAlloc((nuint)Math.Max(1, count) * 32, 16);
    }

    private static void* PackRatios(ReadOnlySpan<Ratio> v)
    {
        var p = (Int128*)RatioBuffer(v.Length);
        for (var i = 0; i < v.Length; i++)
        {
            p[2 * i] = v[i].Num;
            p[(2 * i) + 1] = v[i].Den;
        }

        return p;
    }

    private static Ratio[] UnpackRatios(void* buffer, int count)
    {
        var p = (Int128*)buffer;
        var r = new Ratio[count];
        for (var i = 0; i < count; i++)
        {
            r[i] = new Ratio(p[2 * i], p[(2 * i) + 1]);
        }

        return r;
    }

    private static Ratio[] ExactCall(ReadOnlySpan<sbyte> sig, int arity, ReadOnlySpan<Ratio> a, ReadOnlySpan<Ratio> b, ReadOnlySpan<Ratio> c, int function)
    {
        var n = Dim(sig);
        var pa = PackRatios(a);
        var pb = arity > 1 ? PackRatios(b) : null;
        var pc = arity > 2 ? PackRatios(c) : null;
        var output = RatioBuffer(n);
        try
        {
            var d = default(Detail);
            int code;
            fixed (sbyte* sp = sig)
            {
                code = function switch
                {
                    0 => Native.AssociatorExact(Nz(sp), (nuint)sig.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pc, (nuint)c.Length, output, (nuint)n, &d),
                    1 => Native.InverseExact(Nz(sp), (nuint)sig.Length, pa, (nuint)a.Length, output, (nuint)n, &d),
                    2 => Native.DivRightExact(Nz(sp), (nuint)sig.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, output, (nuint)n, &d),
                    _ => Native.DivLeftExact(Nz(sp), (nuint)sig.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, output, (nuint)n, &d),
                };
            }

            Check(code, in d);
            return UnpackRatios(output, n);
        }
        finally
        {
            NativeMemory.AlignedFree(pa);
            NativeMemory.AlignedFree(pb);
            NativeMemory.AlignedFree(pc);
            NativeMemory.AlignedFree(output);
        }
    }

    /// <summary>Gives the exact associator (a b) c - a (b c).</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="a">An element: 2^n fractions.</param>
    /// <param name="b">An element: 2^n fractions.</param>
    /// <param name="c">An element: 2^n fractions.</param>
    /// <returns>2^n fractions (unit: product of the three units).</returns>
    public static Ratio[] AssociatorExact(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Ratio> a, ReadOnlySpan<Ratio> b, ReadOnlySpan<Ratio> c)
        => ExactCall(sig, 3, a, b, c, 0);

    /// <summary>Gives the exact inverse of a; a zero norm gives the error NoValue.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="a">An element: 2^n fractions.</param>
    /// <returns>2^n fractions (unit: inverse of the unit of a).</returns>
    public static Ratio[] InverseExact(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Ratio> a)
        => ExactCall(sig, 1, a, default, default, 1);

    /// <summary>Gives the exact right quotient a inverse(b).</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="a">The dividend: 2^n fractions.</param>
    /// <param name="b">The divisor: 2^n fractions with a norm that is not 0.</param>
    /// <returns>2^n fractions (unit: unit of a over unit of b).</returns>
    public static Ratio[] DivRightExact(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Ratio> a, ReadOnlySpan<Ratio> b)
        => ExactCall(sig, 2, a, b, default, 2);

    /// <summary>Gives the exact left quotient inverse(b) a.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="a">The dividend: 2^n fractions.</param>
    /// <param name="b">The divisor: 2^n fractions with a norm that is not 0.</param>
    /// <returns>2^n fractions (unit: unit of a over unit of b).</returns>
    public static Ratio[] DivLeftExact(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Ratio> a, ReadOnlySpan<Ratio> b)
        => ExactCall(sig, 2, a, b, default, 3);

    private static Ratio SedenionCall(ReadOnlySpan<Ratio> v, bool determinant)
    {
        var pv = PackRatios(v);
        var output = RatioBuffer(1);
        try
        {
            var d = default(Detail);
            var code = determinant
                ? Native.LeftDeterminant(pv, (nuint)v.Length, output, &d)
                : Native.ZeroDivisorQuartic(pv, (nuint)v.Length, output, &d);
            Check(code, in d);
            return UnpackRatios(output, 1)[0];
        }
        finally
        {
            NativeMemory.AlignedFree(pv);
            NativeMemory.AlignedFree(output);
        }
    }

    /// <summary>Gives the exact quartic of a sedenion; it is 0 for a zero divisor.</summary>
    /// <param name="v">The sedenion: 16 fractions.</param>
    /// <returns>The quartic.</returns>
    public static Ratio ZeroDivisorQuartic(ReadOnlySpan<Ratio> v) => SedenionCall(v, false);

    /// <summary>Gives the exact determinant of the left multiplication matrix of a sedenion.</summary>
    /// <param name="v">The sedenion: 16 fractions.</param>
    /// <returns>The determinant.</returns>
    public static Ratio LeftDeterminant(ReadOnlySpan<Ratio> v) => SedenionCall(v, true);

    private static ValueWithCovariance QuotientU(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> covA, ReadOnlySpan<double> b, ReadOnlySpan<double> covB, bool left)
    {
        var n = Dim(sig);
        CheckLength("a", 0, a.Length, n);
        CheckLength("cov_a", 1, covA.Length, n * n);
        CheckLength("b", 2, b.Length, n);
        CheckLength("cov_b", 3, covB.Length, n * n);
        var value = new double[n];
        var cov = new double[n * n];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (double* ap = a, cap = covA, bp = b, cbp = covB, vp = value, cp = cov)
        {
            code = left
                ? Native.DivLeftU(Nz(sp), (nuint)sig.Length, ap, cap, bp, cbp, vp, cp, &d)
                : Native.DivRightU(Nz(sp), (nuint)sig.Length, ap, cap, bp, cbp, vp, cp, &d);
        }

        Check(code, in d);
        return new ValueWithCovariance(value, cov);
    }

    /// <summary>Gives the right quotient a inverse(b) and its covariance.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="a">The dividend: 2^n numbers.</param>
    /// <param name="covA">The covariance of a: 4^n numbers, row by row.</param>
    /// <param name="b">The divisor: 2^n numbers.</param>
    /// <param name="covB">The covariance of b: 4^n numbers, row by row.</param>
    /// <returns>The quotient and its covariance.</returns>
    public static ValueWithCovariance DivRightU(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> covA, ReadOnlySpan<double> b, ReadOnlySpan<double> covB)
        => QuotientU(sig, a, covA, b, covB, false);

    /// <summary>Gives the left quotient inverse(b) a and its covariance.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="a">The dividend: 2^n numbers.</param>
    /// <param name="covA">The covariance of a: 4^n numbers, row by row.</param>
    /// <param name="b">The divisor: 2^n numbers.</param>
    /// <param name="covB">The covariance of b: 4^n numbers, row by row.</param>
    /// <returns>The quotient and its covariance.</returns>
    public static ValueWithCovariance DivLeftU(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> covA, ReadOnlySpan<double> b, ReadOnlySpan<double> covB)
        => QuotientU(sig, a, covA, b, covB, true);

    /// <summary>
    /// Evaluates a postfix expression and gives the covariance of the result. A step is one number:
    /// k at least 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.
    /// </summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="steps">The steps.</param>
    /// <param name="inputs">The inputs, each 2^n numbers.</param>
    /// <param name="covs">The covariance of each input, each 4^n numbers, row by row.</param>
    /// <returns>The value and its covariance.</returns>
    public static ValueWithCovariance EvaluateU(ReadOnlySpan<sbyte> sig, ReadOnlySpan<int> steps, double[][] inputs, double[][] covs)
    {
        var n = Dim(sig);
        CheckLength("covs", 3, covs.Length, inputs.Length);
        var flat = new double[inputs.Length * n];
        var flatCov = new double[inputs.Length * n * n];
        for (var i = 0; i < inputs.Length; i++)
        {
            CheckLength("inputs", 2, inputs[i].Length, n);
            CheckLength("covs", 3, covs[i].Length, n * n);
            inputs[i].CopyTo(flat, i * n);
            covs[i].CopyTo(flatCov, i * n * n);
        }

        var value = new double[n];
        var cov = new double[n * n];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (int* stp = steps)
        fixed (double* fp = flat, fcp = flatCov, vp = value, cp = cov)
        {
            code = Native.EvaluateU(Nz(sp), (nuint)sig.Length, Nz(stp), (nuint)steps.Length, Nz(fp), Nz(fcp), (nuint)inputs.Length, vp, cp, &d);
        }

        Check(code, in d);
        return new ValueWithCovariance(value, cov);
    }
}
