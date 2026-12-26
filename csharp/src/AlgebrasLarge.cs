using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_algebras_large_work_len")]
    internal static unsafe partial int LargeWorkLen(nuint n, nuint* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_large")]
    internal static unsafe partial int MulLarge(sbyte* gammas, nuint gammasLen, double* a, nuint aLen, double* b, nuint bLen, double* output, nuint outLen, double* work, nuint workLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_large_f32")]
    internal static unsafe partial int MulLargeF32(sbyte* gammas, nuint gammasLen, float* a, nuint aLen, float* b, nuint bLen, float* output, nuint outLen, float* work, nuint workLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_large_fast")]
    internal static unsafe partial int MulLargeFast(sbyte* gammas, nuint gammasLen, double* a, nuint aLen, double* b, nuint bLen, double* output, nuint outLen, double* work, nuint workLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_large_fast_f32")]
    internal static unsafe partial int MulLargeFastF32(sbyte* gammas, nuint gammasLen, float* a, nuint aLen, float* b, nuint bLen, float* output, nuint outLen, float* work, nuint workLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_large_direct")]
    internal static unsafe partial int MulLargeDirect(sbyte* gammas, nuint gammasLen, double* a, nuint aLen, double* b, nuint bLen, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_large_direct_f32")]
    internal static unsafe partial int MulLargeDirectF32(sbyte* gammas, nuint gammasLen, float* a, nuint aLen, float* b, nuint bLen, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_conj_large")]
    internal static unsafe partial int ConjLarge(sbyte* gammas, nuint gammasLen, double* a, nuint aLen, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_conj_large_f32")]
    internal static unsafe partial int ConjLargeF32(sbyte* gammas, nuint gammasLen, float* a, nuint aLen, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_norm_large")]
    internal static unsafe partial int NormLarge(sbyte* gammas, nuint gammasLen, double* a, nuint aLen, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_norm_large_f32")]
    internal static unsafe partial int NormLargeF32(sbyte* gammas, nuint gammasLen, float* a, nuint aLen, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_large_fast_multiplication_count")]
    internal static unsafe partial int LargeFastMultiplicationCount(sbyte* gammas, nuint gammasLen, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_large_multiplication_count")]
    internal static unsafe partial int LargeMultiplicationCount(sbyte* gammas, nuint gammasLen, ulong* output, Detail* detail);
}

public static unsafe partial class Algebras
{
    private static int LargeDim(ReadOnlySpan<sbyte> gammas) =>
        gammas.Length is >= 1 and <= 12 ? 1 << gammas.Length : 1;

    /// <summary>Gives the work-buffer length required by <see cref="MulLarge(ReadOnlySpan{sbyte}, ReadOnlySpan{double}, ReadOnlySpan{double})"/> for dimension <paramref name="n"/> (0 if invalid).</summary>
    /// <param name="n">The algebra dimension (a power of 2 from 2 to 4096).</param>
    /// <returns>The number of work elements, or 0 when <paramref name="n"/> is not valid.</returns>
    public static int LargeWorkLen(int n)
    {
        if (n < 0)
        {
            return 0;
        }

        nuint output = 0;
        var d = default(Detail);
        int code = Native.LargeWorkLen((nuint)n, &output, &d);
        Check(code, in d);
        return checked((int)output);
    }

    /// <summary>Multiplies two large-dimension elements (<c>double</c>), using the fast method above dimension 4.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The first element (2^n numbers).</param>
    /// <param name="b">The second element (2^n numbers).</param>
    /// <returns>The product element.</returns>
    public static double[] MulLarge(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        int n = LargeDim(gammas);
        var output = new double[n];
        var work = new double[Math.Max(1, LargeWorkLen(n))];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        fixed (double* wP = work)
        {
            sbyte dummyG = 0;
            double dummyD = 0;
            code = Native.MulLarge(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyD : aP, (nuint)a.Length, bP == null ? &dummyD : bP, (nuint)b.Length, oP, (nuint)output.Length, wP, (nuint)work.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Multiplies two large-dimension elements (<c>float</c>), using the fast method above dimension 4.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The first element (2^n numbers).</param>
    /// <param name="b">The second element (2^n numbers).</param>
    /// <returns>The product element.</returns>
    public static float[] MulLarge(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        int n = LargeDim(gammas);
        var output = new float[n];
        var work = new float[Math.Max(1, LargeWorkLen(n))];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (float* aP = a)
        fixed (float* bP = b)
        fixed (float* oP = output)
        fixed (float* wP = work)
        {
            sbyte dummyG = 0;
            float dummyF = 0;
            code = Native.MulLargeF32(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyF : aP, (nuint)a.Length, bP == null ? &dummyF : bP, (nuint)b.Length, oP, (nuint)output.Length, wP, (nuint)work.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Multiplies two large-dimension elements (<c>double</c>) using the fast O(N log N) method.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The first element (2^n numbers).</param>
    /// <param name="b">The second element (2^n numbers).</param>
    /// <returns>The product element.</returns>
    public static double[] MulLargeFast(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        int n = LargeDim(gammas);
        var output = new double[n];
        var work = new double[Math.Max(1, LargeWorkLen(n))];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        fixed (double* wP = work)
        {
            sbyte dummyG = 0;
            double dummyD = 0;
            code = Native.MulLargeFast(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyD : aP, (nuint)a.Length, bP == null ? &dummyD : bP, (nuint)b.Length, oP, (nuint)output.Length, wP, (nuint)work.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Multiplies two large-dimension elements (<c>float</c>) using the fast O(N log N) method.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The first element (2^n numbers).</param>
    /// <param name="b">The second element (2^n numbers).</param>
    /// <returns>The product element.</returns>
    public static float[] MulLargeFast(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        int n = LargeDim(gammas);
        var output = new float[n];
        var work = new float[Math.Max(1, LargeWorkLen(n))];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (float* aP = a)
        fixed (float* bP = b)
        fixed (float* oP = output)
        fixed (float* wP = work)
        {
            sbyte dummyG = 0;
            float dummyF = 0;
            code = Native.MulLargeFastF32(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyF : aP, (nuint)a.Length, bP == null ? &dummyF : bP, (nuint)b.Length, oP, (nuint)output.Length, wP, (nuint)work.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Multiplies two large-dimension elements (<c>double</c>) using the direct O(N^2) method.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The first element (2^n numbers).</param>
    /// <param name="b">The second element (2^n numbers).</param>
    /// <returns>The product element.</returns>
    public static double[] MulLargeDirect(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        int n = LargeDim(gammas);
        var output = new double[n];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        {
            sbyte dummyG = 0;
            double dummyD = 0;
            code = Native.MulLargeDirect(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyD : aP, (nuint)a.Length, bP == null ? &dummyD : bP, (nuint)b.Length, oP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Multiplies two large-dimension elements (<c>float</c>) using the direct O(N^2) method.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The first element (2^n numbers).</param>
    /// <param name="b">The second element (2^n numbers).</param>
    /// <returns>The product element.</returns>
    public static float[] MulLargeDirect(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        int n = LargeDim(gammas);
        var output = new float[n];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (float* aP = a)
        fixed (float* bP = b)
        fixed (float* oP = output)
        {
            sbyte dummyG = 0;
            float dummyF = 0;
            code = Native.MulLargeDirectF32(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyF : aP, (nuint)a.Length, bP == null ? &dummyF : bP, (nuint)b.Length, oP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the conjugate of a large-dimension element (<c>double</c>).</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The element (2^n numbers).</param>
    /// <returns>The conjugate element.</returns>
    public static double[] ConjLarge(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<double> a)
    {
        int n = LargeDim(gammas);
        var output = new double[n];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (double* aP = a)
        fixed (double* oP = output)
        {
            sbyte dummyG = 0;
            double dummyD = 0;
            code = Native.ConjLarge(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyD : aP, (nuint)a.Length, oP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the conjugate of a large-dimension element (<c>float</c>).</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The element (2^n numbers).</param>
    /// <returns>The conjugate element.</returns>
    public static float[] ConjLarge(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<float> a)
    {
        int n = LargeDim(gammas);
        var output = new float[n];
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (float* aP = a)
        fixed (float* oP = output)
        {
            sbyte dummyG = 0;
            float dummyF = 0;
            code = Native.ConjLargeF32(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyF : aP, (nuint)a.Length, oP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the norm of a large-dimension element (<c>double</c>).</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The element (2^n numbers).</param>
    /// <returns>The norm.</returns>
    public static double NormLarge(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<double> a)
    {
        double output = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (double* aP = a)
        {
            sbyte dummyG = 0;
            double dummyD = 0;
            code = Native.NormLarge(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyD : aP, (nuint)a.Length, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the norm of a large-dimension element (<c>float</c>).</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <param name="a">The element (2^n numbers).</param>
    /// <returns>The norm.</returns>
    public static float NormLarge(ReadOnlySpan<sbyte> gammas, ReadOnlySpan<float> a)
    {
        float output = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        fixed (float* aP = a)
        {
            sbyte dummyG = 0;
            float dummyF = 0;
            code = Native.NormLargeF32(gP == null ? &dummyG : gP, (nuint)gammas.Length, aP == null ? &dummyF : aP, (nuint)a.Length, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the scalar multiplication count of <see cref="MulLargeFast(ReadOnlySpan{sbyte}, ReadOnlySpan{double}, ReadOnlySpan{double})"/>.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <returns>The multiplication count.</returns>
    public static ulong LargeFastMultiplicationCount(ReadOnlySpan<sbyte> gammas)
    {
        ulong output = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        {
            sbyte dummyG = 0;
            code = Native.LargeFastMultiplicationCount(gP == null ? &dummyG : gP, (nuint)gammas.Length, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the scalar multiplication count of <see cref="MulLarge(ReadOnlySpan{sbyte}, ReadOnlySpan{double}, ReadOnlySpan{double})"/>.</summary>
    /// <param name="gammas">The 1 to 12 gamma values, each -1 or +1.</param>
    /// <returns>The multiplication count.</returns>
    public static ulong LargeMultiplicationCount(ReadOnlySpan<sbyte> gammas)
    {
        ulong output = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* gP = gammas)
        {
            sbyte dummyG = 0;
            code = Native.LargeMultiplicationCount(gP == null ? &dummyG : gP, (nuint)gammas.Length, &output, &d);
        }

        Check(code, in d);
        return output;
    }
}
