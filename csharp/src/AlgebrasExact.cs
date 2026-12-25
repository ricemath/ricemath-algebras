using System.Numerics;
using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

/// <summary>A closed interval of finite numbers with <c>Lo</c> not above <c>Hi</c>.</summary>
/// <param name="Lo">The lower bound.</param>
/// <param name="Hi">The upper bound.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Interval(double Lo, double Hi);

/// <summary>A value and its covariance, row by row.</summary>
/// <param name="Value">The value.</param>
/// <param name="Covariance">The covariance matrix, row by row.</param>
public sealed record UncertainResult(double[] Value, double[] Covariance);

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_algebras_ratio_inverse")]
    internal static unsafe partial int RatioInverse(Int128* x, Int128* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_big_ratio_quotient", StringMarshalling = StringMarshalling.Utf8)]
    internal static unsafe partial int BigRatioQuotient(string x, string y, byte* output, nuint cap, nuint* needed, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_interval_mul")]
    internal static unsafe partial int IntervalMul(sbyte* sig, nuint sigLen, Interval* a, nuint aLen, Interval* b, nuint bLen, Interval* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_interval_norm")]
    internal static unsafe partial int IntervalNorm(sbyte* sig, nuint sigLen, Interval* a, nuint aLen, Interval* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_octonion_mul")]
    internal static unsafe partial int SplitOctonionMul(double* a, nuint aLen, double* b, nuint bLen, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_rotate")]
    internal static unsafe partial int Rotate(double* q, double* v, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_rotation_to_matrix")]
    internal static unsafe partial int RotationToMatrix(double* q, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_from_axis_angle")]
    internal static unsafe partial int FromAxisAngle(double* axis, double angle, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_angle_between")]
    internal static unsafe partial int AngleBetween(double* a, double* b, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_slerp")]
    internal static unsafe partial int Slerp(double* a, double* b, double t, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_rotate_u")]
    internal static unsafe partial int RotateU(double* q, double* cq, double* v, double* cv, double* output, double* cov, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_compose_u")]
    internal static unsafe partial int ComposeU(double* a, double* ca, double* b, double* cb, double* output, double* cov, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_inverse_rotation_u")]
    internal static unsafe partial int InverseRotationU(double* q, double* cq, double* output, double* cov, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mul_u")]
    internal static unsafe partial int MulU(sbyte* sig, nuint sigLen, double* a, double* ca, double* b, double* cb, double* output, double* cov, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_table_product")]
    internal static unsafe partial int OctonionTableProduct(int table, nuint i, nuint j, sbyte* sign, nuint* index, Detail* detail);
}

/// <summary>Rotations, uncertain forms, intervals, big fractions and the octonion tables.</summary>
public static unsafe partial class Algebras
{
    /// <summary>Rotates a vector by a unit quaternion.</summary>
    /// <param name="q">The quaternion (w, x, y, z): 4 numbers.</param>
    /// <param name="v">The vector: 3 numbers.</param>
    /// <returns>The rotated vector, 3 numbers.</returns>
    public static double[] Rotate(ReadOnlySpan<double> q, ReadOnlySpan<double> v)
    {
        CheckLength("q", 0, q.Length, 4);
        CheckLength("v", 1, v.Length, 3);
        var output = new double[3];
        var d = default(Detail);
        int code;
        fixed (double* qP = q)
        fixed (double* vP = v)
        fixed (double* oP = output)
        {
            code = Native.Rotate(qP, vP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the rotation matrix of a quaternion.</summary>
    /// <param name="q">The quaternion (w, x, y, z): 4 numbers.</param>
    /// <returns>The matrix of 3 by 3, 9 numbers row by row.</returns>
    public static double[] RotationToMatrix(ReadOnlySpan<double> q)
    {
        CheckLength("q", 0, q.Length, 4);
        var output = new double[9];
        var d = default(Detail);
        int code;
        fixed (double* qP = q)
        fixed (double* oP = output)
        {
            code = Native.RotationToMatrix(qP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the unit quaternion of a rotation about an axis.</summary>
    /// <param name="axis">The axis: 3 numbers.</param>
    /// <param name="angle">The angle in radians.</param>
    /// <returns>The quaternion (w, x, y, z), 4 numbers.</returns>
    public static double[] FromAxisAngle(ReadOnlySpan<double> axis, double angle)
    {
        CheckLength("axis", 0, axis.Length, 3);
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* aP = axis)
        fixed (double* oP = output)
        {
            code = Native.FromAxisAngle(aP, angle, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the angle between two rotations.</summary>
    /// <param name="a">A quaternion (w, x, y, z): 4 numbers.</param>
    /// <param name="b">A quaternion (w, x, y, z): 4 numbers.</param>
    /// <returns>The angle in radians.</returns>
    public static double AngleBetween(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        double output;
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        {
            code = Native.AngleBetween(aP, bP, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the spherical interpolation between two rotations.</summary>
    /// <param name="a">A quaternion (w, x, y, z): 4 numbers.</param>
    /// <param name="b">A quaternion (w, x, y, z): 4 numbers.</param>
    /// <param name="t">The parameter: 0 gives a and 1 gives b.</param>
    /// <returns>The quaternion (w, x, y, z), 4 numbers.</returns>
    public static double[] Slerp(ReadOnlySpan<double> a, ReadOnlySpan<double> b, double t)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        {
            code = Native.Slerp(aP, bP, t, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>The product of two elements of the split octonions (fast form).</summary>
    /// <param name="a">An element: 8 numbers.</param>
    /// <param name="b">An element: 8 numbers.</param>
    /// <returns>The product, 8 numbers.</returns>
    public static double[] SplitOctonionMul(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[8];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        {
            code = Native.SplitOctonionMul(Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, oP, 8, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Rotates a vector by a quaternion with uncertainty.</summary>
    /// <param name="q">The quaternion: 4 numbers.</param>
    /// <param name="cq">The covariance of the quaternion: 9 numbers.</param>
    /// <param name="v">The vector: 3 numbers.</param>
    /// <param name="cv">The covariance of the vector: 9 numbers.</param>
    /// <returns>The vector and its covariance.</returns>
    public static UncertainResult RotateU(ReadOnlySpan<double> q, ReadOnlySpan<double> cq, ReadOnlySpan<double> v, ReadOnlySpan<double> cv)
    {
        CheckLength("q", 0, q.Length, 4);
        CheckLength("cq", 1, cq.Length, 9);
        CheckLength("v", 2, v.Length, 3);
        CheckLength("cv", 3, cv.Length, 9);
        var output = new double[3];
        var cov = new double[9];
        var d = default(Detail);
        int code;
        fixed (double* qP = q)
        fixed (double* cqP = cq)
        fixed (double* vP = v)
        fixed (double* cvP = cv)
        fixed (double* oP = output)
        fixed (double* cP = cov)
        {
            code = Native.RotateU(qP, cqP, vP, cvP, oP, cP, &d);
        }

        Check(code, in d);
        return new UncertainResult(output, cov);
    }

    /// <summary>Composes two rotations with uncertainty.</summary>
    /// <param name="a">A quaternion: 4 numbers.</param>
    /// <param name="ca">The covariance of a: 9 numbers.</param>
    /// <param name="b">A quaternion: 4 numbers.</param>
    /// <param name="cb">The covariance of b: 9 numbers.</param>
    /// <returns>The quaternion and its covariance.</returns>
    public static UncertainResult ComposeU(ReadOnlySpan<double> a, ReadOnlySpan<double> ca, ReadOnlySpan<double> b, ReadOnlySpan<double> cb)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("ca", 1, ca.Length, 9);
        CheckLength("b", 2, b.Length, 4);
        CheckLength("cb", 3, cb.Length, 9);
        var output = new double[4];
        var cov = new double[9];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* caP = ca)
        fixed (double* bP = b)
        fixed (double* cbP = cb)
        fixed (double* oP = output)
        fixed (double* cP = cov)
        {
            code = Native.ComposeU(aP, caP, bP, cbP, oP, cP, &d);
        }

        Check(code, in d);
        return new UncertainResult(output, cov);
    }

    /// <summary>Inverts a rotation with uncertainty.</summary>
    /// <param name="q">The quaternion: 4 numbers.</param>
    /// <param name="cq">The covariance of the quaternion: 9 numbers.</param>
    /// <returns>The quaternion and its covariance.</returns>
    public static UncertainResult InverseRotationU(ReadOnlySpan<double> q, ReadOnlySpan<double> cq)
    {
        CheckLength("q", 0, q.Length, 4);
        CheckLength("cq", 1, cq.Length, 9);
        var output = new double[4];
        var cov = new double[9];
        var d = default(Detail);
        int code;
        fixed (double* qP = q)
        fixed (double* cqP = cq)
        fixed (double* oP = output)
        fixed (double* cP = cov)
        {
            code = Native.InverseRotationU(qP, cqP, oP, cP, &d);
        }

        Check(code, in d);
        return new UncertainResult(output, cov);
    }

    /// <summary>The product <c>a b</c> with uncertainty.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values.</param>
    /// <param name="a">An element: 2^n numbers.</param>
    /// <param name="covA">The covariance of a: (2^n)^2 numbers.</param>
    /// <param name="b">An element: 2^n numbers.</param>
    /// <param name="covB">The covariance of b: (2^n)^2 numbers.</param>
    /// <returns>The product and its covariance.</returns>
    public static UncertainResult MulU(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> covA, ReadOnlySpan<double> b, ReadOnlySpan<double> covB)
    {
        var n = Dim(sig);
        CheckLength("a", 0, a.Length, n);
        CheckLength("cov_a", 1, covA.Length, n * n);
        CheckLength("b", 2, b.Length, n);
        CheckLength("cov_b", 3, covB.Length, n * n);
        var output = new double[n];
        var cov = new double[n * n];
        var d = default(Detail);
        int code;
        fixed (sbyte* sP = sig)
        fixed (double* aP = a)
        fixed (double* caP = covA)
        fixed (double* bP = b)
        fixed (double* cbP = covB)
        fixed (double* oP = output)
        fixed (double* cP = cov)
        {
            code = Native.MulU(Nz(sP), (nuint)sig.Length, aP, caP, bP, cbP, oP, cP, &d);
        }

        Check(code, in d);
        return new UncertainResult(output, cov);
    }

    /// <summary>The product of two elements with interval coefficients.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values.</param>
    /// <param name="a">An element: 2^n intervals.</param>
    /// <param name="b">An element: 2^n intervals.</param>
    /// <returns>The intervals of the product.</returns>
    public static Interval[] IntervalMul(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a, ReadOnlySpan<Interval> b)
    {
        var n = Dim(sig);
        var output = new Interval[n];
        var d = default(Detail);
        int code;
        fixed (sbyte* sP = sig)
        fixed (Interval* aP = a)
        fixed (Interval* bP = b)
        fixed (Interval* oP = output)
        {
            code = Native.IntervalMul(Nz(sP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, oP, (nuint)n, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>The norm of an element with interval coefficients.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values.</param>
    /// <param name="a">An element: 2^n intervals.</param>
    /// <returns>The interval of the norm.</returns>
    public static Interval IntervalNorm(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a)
    {
        Interval output;
        var d = default(Detail);
        int code;
        fixed (sbyte* sP = sig)
        fixed (Interval* aP = a)
        {
            code = Native.IntervalNorm(Nz(sP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Divides two big fractions given as decimal text.</summary>
    /// <param name="x">The dividend, text "p/q" or "p".</param>
    /// <param name="y">The divisor, text "p/q" or "p".</param>
    /// <returns>The quotient in lowest terms, text "p/q" or "p".</returns>
    public static string BigRatioQuotient(string x, string y)
    {
        var d = default(Detail);
        nuint needed;
        var code = Native.BigRatioQuotient(x, y, null, 0, &needed, &d);
        Check(code, in d);
        var buffer = new byte[(int)needed];
        fixed (byte* bP = buffer)
        {
            code = Native.BigRatioQuotient(x, y, bP, needed, &needed, &d);
        }

        Check(code, in d);
        return System.Text.Encoding.UTF8.GetString(buffer, 0, buffer.Length - 1);
    }

    /// <summary>Gives the exact inverse of a fraction.</summary>
    /// <param name="num">The numerator.</param>
    /// <param name="den">The denominator.</param>
    /// <returns>The numerator and the denominator of the inverse, in lowest terms.</returns>
    public static (BigInteger Num, BigInteger Den) RatioInverse(BigInteger num, BigInteger den)
    {
        if (BigInteger.Abs(num) > (BigInteger)Int128.MaxValue || BigInteger.Abs(den) > (BigInteger)Int128.MaxValue)
        {
            throw new AlgebrasException(ErrorKind.InvalidInput, 0, "ratio", "the number does not fit in 128 bits");
        }

        var block = (Int128*)NativeMemory.AlignedAlloc(64, 16);
        try
        {
            block[0] = (Int128)num;
            block[1] = (Int128)den;
            var d = default(Detail);
            var code = Native.RatioInverse(block, block + 2, &d);
            Check(code, in d);
            return ((BigInteger)block[2], (BigInteger)block[3]);
        }
        finally
        {
            NativeMemory.AlignedFree(block);
        }
    }

    /// <summary>Gives the sign and the index of the product of two basis elements of the octonions.</summary>
    /// <param name="table">0 for the doubling table, 1 for the cycling table.</param>
    /// <param name="i">The first index, 0 to 7.</param>
    /// <param name="j">The second index, 0 to 7.</param>
    /// <returns>The sign and the index of the product.</returns>
    public static BasisProduct TableProduct(int table, nuint i, nuint j)
    {
        sbyte sign;
        nuint index;
        var d = default(Detail);
        var code = Native.OctonionTableProduct(table, i, j, &sign, &index, &d);
        Check(code, in d);
        return new BasisProduct(sign, index);
    }
}
