// Hand written for the functions of capi/include/ricemath_algebras_octonion.h: integral quaternions and octonions,
// zero divisors to dimension 64 and octonion symmetries.
using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

public static unsafe partial class Algebras
{
    private delegate int NativeCollect(nint callback, nint ctx, Detail* detail);

    private static long[][] Collect(int dim, NativeCollect run)
    {
        var rows = new List<long[]>();
        var handle = GCHandle.Alloc((rows, dim));
        var d = default(Detail);
        int code;
        try
        {
            code = run((nint)(delegate* unmanaged[Cdecl]<long*, nint, void>)&OnElement, GCHandle.ToIntPtr(handle), &d);
        }
        finally
        {
            handle.Free();
        }

        Check(code, in d);
        return [.. rows];
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    private static void OnElement(long* element, nint ctx)
    {
        var (rows, dim) = ((List<long[]>, int))GCHandle.FromIntPtr(ctx).Target!;
        rows.Add(new ReadOnlySpan<long>(element, dim).ToArray());
    }

    private static int ZeroDivisorDim(ReadOnlySpan<sbyte> sig)
    {
        if (sig.Length > 6)
        {
            throw new AlgebrasException(ErrorKind.InvalidInput, 0, "sig", "at most 6 gamma values")
            {
                Expected = 6,
                Found = (ulong)sig.Length,
            };
        }

        return 1 << sig.Length;
    }

    private static int SideCode(string side)
    {
        return side switch
        {
            "left" => 0,
            "right" => 1,
            _ => throw new AlgebrasException(ErrorKind.InvalidInput, 1, "side", "side must be \"left\" or \"right\""),
        };
    }

    /// <summary>Tests whether the element is a Hurwitz quaternion.</summary>
    /// <param name="x">the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns><c>true</c> when it is</returns>
    public static bool IsHurwitz(ReadOnlySpan<long> x)
    {
        CheckLength("x", 0, x.Length, 4);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* xP = x)
        {
            code = Native.IsHurwitz(xP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Multiplies two Hurwitz quaternions.</summary>
    /// <param name="a">the first factor: the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <param name="b">the second factor: the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the product, in the same form</returns>
    public static long[] HurwitzMul(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* oP = output)
        {
            code = Native.HurwitzMul(aP, bP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the norm of a Hurwitz quaternion.</summary>
    /// <param name="a">the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the norm</returns>
    public static long HurwitzNorm(ReadOnlySpan<long> a)
    {
        CheckLength("a", 0, a.Length, 4);
        long output = 0;
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        {
            code = Native.HurwitzNorm(aP, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Counts the Hurwitz quaternions of norm n.</summary>
    /// <param name="n">the norm, a whole number from 0</param>
    /// <returns>the number of elements</returns>
    public static ulong HurwitzCount(ulong n)
    {
        ulong output = 0;
        var d = default(Detail);
        int code;
        {
            code = Native.HurwitzCount(n, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.</summary>
    /// <param name="n">the norm, a whole number from 0</param>
    /// <returns>the elements, each in the same form</returns>
    public static long[][] HurwitzForEach(ulong n)
    {
        return Collect(4, (callback, ctx, d) => Native.HurwitzForEach(n, callback, ctx, d));
    }

    /// <summary>Gives a Hurwitz quaternion of norm 1 by its index.</summary>
    /// <param name="index">the index of the unit, from 0</param>
    /// <returns>the unit</returns>
    public static long[] HurwitzUnit(nuint index)
    {
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* oP = output)
        {
            code = Native.HurwitzUnit(index, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the Hurwitz quaternion nearest to a point.</summary>
    /// <param name="p">the point: 4 real coordinates (not doubled)</param>
    /// <returns>the nearest element</returns>
    public static long[] HurwitzNearest(ReadOnlySpan<double> p)
    {
        CheckLength("p", 0, p.Length, 4);
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (double* pP = p)
        fixed (long* oP = output)
        {
            code = Native.HurwitzNearest(pP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the Hurwitz quaternion nearest to a point with exact rational coordinates.</summary>
    /// <param name="num">the 4 numerators</param>
    /// <param name="den">the 4 denominators, each above 0</param>
    /// <returns>the nearest element</returns>
    public static long[] HurwitzNearestExact(ReadOnlySpan<long> num, ReadOnlySpan<long> den)
    {
        CheckLength("num", 0, num.Length, 4);
        CheckLength("den", 1, den.Length, 4);
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* numP = num)
        fixed (long* denP = den)
        fixed (long* oP = output)
        {
            code = Native.HurwitzNearestExact(numP, denP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Divides with remainder on the right; the remainder has a smaller norm than b.</summary>
    /// <param name="a">the dividend: the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <param name="b">the divisor, not zero: the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the quotient and the remainder</returns>
    public static (long[] Quotient, long[] Remainder) HurwitzDivRemRight(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var quotient = new long[4];
        var remainder = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* qP = quotient)
        fixed (long* rP = remainder)
        {
            code = Native.HurwitzDivRemRight(aP, bP, qP, rP, &d);
        }

        Check(code, in d);
        return (quotient, remainder);
    }

    /// <summary>Divides with remainder on the left; the remainder has a smaller norm than b.</summary>
    /// <param name="a">the dividend: the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <param name="b">the divisor, not zero: the 4 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the quotient and the remainder</returns>
    public static (long[] Quotient, long[] Remainder) HurwitzDivRemLeft(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var quotient = new long[4];
        var remainder = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* qP = quotient)
        fixed (long* rP = remainder)
        {
            code = Native.HurwitzDivRemLeft(aP, bP, qP, rP, &d);
        }

        Check(code, in d);
        return (quotient, remainder);
    }

    /// <summary>Tests whether the element is a integral octonion.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="x">the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns><c>true</c> when it is</returns>
    public static bool IsIntegralOctonion(int order, ReadOnlySpan<long> x)
    {
        CheckLength("x", 1, x.Length, 8);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* xP = x)
        {
            code = Native.IsIntegralOctonion((nuint)order, xP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Multiplies two integral octonions.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="a">the first factor: the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <param name="b">the second factor: the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the product, in the same form</returns>
    public static long[] IntegralOctonionMul(int order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 1, a.Length, 8);
        CheckLength("b", 2, b.Length, 8);
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* oP = output)
        {
            code = Native.IntegralOctonionMul((nuint)order, aP, bP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the norm of a integral octonion.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="a">the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the norm</returns>
    public static long OctonionNorm(int order, ReadOnlySpan<long> a)
    {
        CheckLength("a", 1, a.Length, 8);
        long output = 0;
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        {
            code = Native.OctonionNorm((nuint)order, aP, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Counts the integral octonions of norm n.</summary>
    /// <param name="n">the norm, a whole number from 0</param>
    /// <returns>the number of elements</returns>
    public static ulong OctonionCount(ulong n)
    {
        ulong output = 0;
        var d = default(Detail);
        int code;
        {
            code = Native.OctonionCount(n, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Lists the integral octonions of norm n. The list is held in memory: the library bounds n.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="n">the norm, a whole number from 0</param>
    /// <returns>the elements, each in the same form</returns>
    public static long[][] OctonionForEach(int order, ulong n)
    {
        return Collect(8, (callback, ctx, d) => Native.OctonionForEach((nuint)order, n, callback, ctx, d));
    }

    /// <summary>Gives a integral octonion of norm 1 by its index.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="index">the index of the unit, from 0</param>
    /// <returns>the unit</returns>
    public static long[] OctonionUnit(int order, nuint index)
    {
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* oP = output)
        {
            code = Native.OctonionUnit((nuint)order, index, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the integral octonion nearest to a point.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="p">the point: 8 real coordinates (not doubled)</param>
    /// <returns>the nearest element</returns>
    public static long[] OctonionNearest(int order, ReadOnlySpan<double> p)
    {
        CheckLength("p", 1, p.Length, 8);
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (double* pP = p)
        fixed (long* oP = output)
        {
            code = Native.OctonionNearest((nuint)order, pP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the integral octonion nearest to a point with exact rational coordinates.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="num">the 8 numerators</param>
    /// <param name="den">the 8 denominators, each above 0</param>
    /// <returns>the nearest element</returns>
    public static long[] OctonionNearestExact(int order, ReadOnlySpan<long> num, ReadOnlySpan<long> den)
    {
        CheckLength("num", 1, num.Length, 8);
        CheckLength("den", 2, den.Length, 8);
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* numP = num)
        fixed (long* denP = den)
        fixed (long* oP = output)
        {
            code = Native.OctonionNearestExact((nuint)order, numP, denP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Divides with remainder on the right; the remainder has a smaller norm than b.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="a">the dividend: the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <param name="b">the divisor, not zero: the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the quotient and the remainder</returns>
    public static (long[] Quotient, long[] Remainder) OctonionDivRemRight(int order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 1, a.Length, 8);
        CheckLength("b", 2, b.Length, 8);
        var quotient = new long[8];
        var remainder = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* qP = quotient)
        fixed (long* rP = remainder)
        {
            code = Native.OctonionDivRemRight((nuint)order, aP, bP, qP, rP, &d);
        }

        Check(code, in d);
        return (quotient, remainder);
    }

    /// <summary>Divides with remainder on the left; the remainder has a smaller norm than b.</summary>
    /// <param name="order">the order of the integral octonions, from 1 to 7</param>
    /// <param name="a">the dividend: the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <param name="b">the divisor, not zero: the 8 doubled coordinates (the value 1/2 is the number 1)</param>
    /// <returns>the quotient and the remainder</returns>
    public static (long[] Quotient, long[] Remainder) OctonionDivRemLeft(int order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 1, a.Length, 8);
        CheckLength("b", 2, b.Length, 8);
        var quotient = new long[8];
        var remainder = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* qP = quotient)
        fixed (long* rP = remainder)
        {
            code = Native.OctonionDivRemLeft((nuint)order, aP, bP, qP, rP, &d);
        }

        Check(code, in d);
        return (quotient, remainder);
    }

    /// <summary>Gives the size of the work array that the zero-divisor tests need.</summary>
    /// <param name="levels">the number of gamma values, at most 6</param>
    /// <returns>the number of entries</returns>
    public static nuint ZeroDivisorWorkLen(nuint levels)
    {
        nuint output = 0;
        var d = default(Detail);
        int code;
        {
            code = Native.ZeroDivisorWorkLen(levels, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests whether the element is a zero divisor.</summary>
    /// <param name="sig">the gamma values of the algebra: at most 6 values, each -1, 0 or 1</param>
    /// <param name="side">the side: "left" or "right"</param>
    /// <param name="v">the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)</param>
    /// <returns><c>true</c> when it is a zero divisor</returns>
    public static bool IsZeroDivisorIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<long> v)
    {
        var dim = ZeroDivisorDim(sig);
        var sideCode = SideCode(side);
        CheckLength("v", 2, v.Length, dim);
        var work = new long[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sigP = sig)
        fixed (long* vP = v)
        fixed (long* wP = work)
        {
            code = Native.IsZeroDivisorIn(Nz(sigP), (nuint)sig.Length, sideCode, vP, (nuint)dim, wP, (nuint)work.Length - 1, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Tests whether the element is a zero divisor, with a float test that may not decide.</summary>
    /// <param name="sig">the gamma values of the algebra: at most 6 values, each -1, 0 or 1</param>
    /// <param name="side">the side: "left" or "right"</param>
    /// <param name="v">the element: 2^n numbers for n gamma values</param>
    /// <returns><c>true</c> or <c>false</c>, or <c>null</c> when the float test cannot decide</returns>
    public static bool? IsZeroDivisorFloatIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<double> v)
    {
        var dim = ZeroDivisorDim(sig);
        var sideCode = SideCode(side);
        CheckLength("v", 2, v.Length, dim);
        var work = new double[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sigP = sig)
        fixed (double* vP = v)
        fixed (double* wP = work)
        {
            code = Native.IsZeroDivisorFloatIn(Nz(sigP), (nuint)sig.Length, sideCode, vP, (nuint)dim, wP, (nuint)work.Length - 1, &flag, &d);
        }

        Check(code, in d);
        return flag == 2 ? null : (flag == 1);
    }

    /// <summary>Gives a basis of the annihilator of the element.</summary>
    /// <param name="sig">the gamma values of the algebra: at most 6 values, each -1, 0 or 1</param>
    /// <param name="side">the side: "left" or "right"</param>
    /// <param name="v">the element: 2^n numbers for n gamma values, whole numbers (doubled coordinates)</param>
    /// <returns>the basis vectors of the annihilator, one per row</returns>
    public static long[][] AnnihilatorIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<long> v)
    {
        var dim = ZeroDivisorDim(sig);
        var sideCode = SideCode(side);
        CheckLength("v", 2, v.Length, dim);
        var work = new long[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var output = new long[dim * dim];
        nuint count = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sigP = sig)
        fixed (long* vP = v)
        fixed (long* wP = work)
        fixed (long* oP = output)
        {
            code = Native.AnnihilatorIn(Nz(sigP), (nuint)sig.Length, sideCode, vP, (nuint)dim, wP, (nuint)work.Length - 1, oP, (nuint)output.Length, &count, &d);
        }

        Check(code, in d);
        var rows = new long[(int)count][];
        for (var r = 0; r < rows.Length; r++)
        {
            rows[r] = output.AsSpan(r * dim, dim).ToArray();
        }

        return rows;
    }

    /// <summary>Gives a basis of the annihilator of the element.</summary>
    /// <param name="sig">the gamma values of the algebra: at most 6 values, each -1, 0 or 1</param>
    /// <param name="side">the side: "left" or "right"</param>
    /// <param name="v">the element: 2^n numbers for n gamma values</param>
    /// <returns>the basis vectors of the annihilator, one per row</returns>
    public static double[][] AnnihilatorFloatIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<double> v)
    {
        var dim = ZeroDivisorDim(sig);
        var sideCode = SideCode(side);
        CheckLength("v", 2, v.Length, dim);
        var work = new double[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var output = new double[dim * dim];
        nuint count = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sigP = sig)
        fixed (double* vP = v)
        fixed (double* wP = work)
        fixed (double* oP = output)
        {
            code = Native.AnnihilatorFloatIn(Nz(sigP), (nuint)sig.Length, sideCode, vP, (nuint)dim, wP, (nuint)work.Length - 1, oP, (nuint)output.Length, &count, &d);
        }

        Check(code, in d);
        var rows = new double[(int)count][];
        for (var r = 0; r < rows.Length; r++)
        {
            rows[r] = output.AsSpan(r * dim, dim).ToArray();
        }

        return rows;
    }

    /// <summary>Counts the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.</summary>
    /// <param name="levels">the number of doublings, at most 6</param>
    /// <returns>the number of elements and the number of planes</returns>
    public static (nuint Elements, nuint Planes) TwoTermZeroDivisorCount(nuint levels)
    {
        nuint elements = 0;
        nuint planes = 0;
        var d = default(Detail);
        int code;
        {
            code = Native.TwoTermZeroDivisorCount(levels, &elements, &planes, &d);
        }

        Check(code, in d);
        return (elements, planes);
    }

    /// <summary>Lists the planes of the two-term zero divisors of the Cayley-Dickson algebra of dimension 2^levels.</summary>
    /// <param name="levels">the number of doublings, at most 6</param>
    /// <returns>the planes, each a pair of basis indices</returns>
    public static byte[][] TwoTermZeroDivisorPlanes(nuint levels)
    {
        var planes = (int)TwoTermZeroDivisorCount(levels).Planes;
        var output = new byte[(2 * planes) + 1];
        nuint total = 0;
        var d = default(Detail);
        int code;
        fixed (byte* oP = output)
        {
            code = Native.TwoTermZeroDivisorPlanes(levels, oP, (nuint)planes, &total, &d);
        }

        Check(code, in d);
        var rows = new byte[planes][];
        for (var r = 0; r < planes; r++)
        {
            rows[r] = output.AsSpan(2 * r, 2).ToArray();
        }

        return rows;
    }

    /// <summary>Gives the four angles of the annihilators of two zero divisors of dimension 16.</summary>
    /// <param name="v">the first argument</param>
    /// <param name="u">the second argument</param>
    /// <returns>the four angles, in radians</returns>
    public static double[] AnnihilatorAngles(ReadOnlySpan<double> v, ReadOnlySpan<double> u)
    {
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* vP = v)
        fixed (double* uP = u)
        fixed (double* oP = output)
        {
            code = Native.AnnihilatorAngles(Nz(vP), (nuint)v.Length, Nz(uP), (nuint)u.Length, oP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Builds the zero divisor of dimension 16 from two octonions.</summary>
    /// <param name="a">the first argument</param>
    /// <param name="b">the second argument</param>
    /// <returns>the zero divisor: 16 numbers</returns>
    public static double[] ZeroDivisorFromOctonions(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[16];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        {
            code = Native.ZeroDivisorFromOctonions(Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, oP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the derivation matrix of an octonion pair. The float form.</summary>
    /// <param name="a">the first octonion: 8 numbers</param>
    /// <param name="b">the second octonion: 8 numbers</param>
    /// <returns>the matrix of 8 by 8: 64 numbers row by row</returns>
    public static double[] DerivationMatrix(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        CheckLength("a", 0, a.Length, 8);
        CheckLength("b", 1, b.Length, 8);
        var output = new double[64];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* oP = output)
        {
            code = Native.DerivationMatrix(aP, bP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests whether a matrix is a derivation of the octonions. The float form.</summary>
    /// <param name="m">the matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns><c>true</c> when it is</returns>
    public static bool IsDerivation(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.IsDerivation(mP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Tests whether a matrix is a automorphism of the octonions. The float form.</summary>
    /// <param name="m">the matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns><c>true</c> when it is</returns>
    public static bool IsAutomorphism(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.IsAutomorphism(mP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives the 14 derivation matrices that span the derivation algebra. The float form.</summary>
    /// <returns>14 matrices, each 64 numbers row by row</returns>
    public static double[][] DerivationBasis()
    {
        var output = new double[896];
        var d = default(Detail);
        int code;
        fixed (double* oP = output)
        {
            code = Native.DerivationBasis(oP, &d);
        }

        Check(code, in d);
        var rows = new double[14][];
        for (var r = 0; r < 14; r++)
        {
            rows[r] = output.AsSpan(r * 64, 64).ToArray();
        }

        return rows;
    }

    /// <summary>Gives the automorphism matrix of a triple of octonions. The float form.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <returns>the matrix of 8 by 8: 64 numbers row by row</returns>
    public static double[] AutomorphismFromTriple(ReadOnlySpan<double> u)
    {
        CheckLength("u", 0, u.Length, 24);
        var output = new double[64];
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* oP = output)
        {
            code = Native.AutomorphismFromTriple(uP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the three triality matrices of a triple of octonions. The float form.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <returns>3 matrices, each 64 numbers row by row</returns>
    public static double[][] TrialityMatrices(ReadOnlySpan<double> u)
    {
        CheckLength("u", 0, u.Length, 24);
        var output = new double[192];
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* oP = output)
        {
            code = Native.TrialityMatrices(uP, oP, &d);
        }

        Check(code, in d);
        var rows = new double[3][];
        for (var r = 0; r < 3; r++)
        {
            rows[r] = output.AsSpan(r * 64, 64).ToArray();
        }

        return rows;
    }

    /// <summary>Tests the triality identity for a triple and two octonions. The float form.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <param name="x">the first octonion: 8 numbers</param>
    /// <param name="y">the second octonion: 8 numbers</param>
    /// <returns><c>true</c> when the identity holds</returns>
    public static bool TrialityIdentityHolds(ReadOnlySpan<double> u, ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        CheckLength("u", 0, u.Length, 24);
        CheckLength("x", 1, x.Length, 8);
        CheckLength("y", 2, y.Length, 8);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* xP = x)
        fixed (double* yP = y)
        {
            code = Native.TrialityIdentityHolds(uP, xP, yP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives the derivation matrix of an octonion pair. The exact (whole numbers) form.</summary>
    /// <param name="a">the first octonion: 8 numbers</param>
    /// <param name="b">the second octonion: 8 numbers</param>
    /// <returns>the matrix of 8 by 8: 64 numbers row by row</returns>
    public static long[] DerivationMatrixI64(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 8);
        CheckLength("b", 1, b.Length, 8);
        var output = new long[64];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* oP = output)
        {
            code = Native.DerivationMatrixI64(aP, bP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests whether a matrix is a derivation of the octonions. The exact (whole numbers) form.</summary>
    /// <param name="m">the matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns><c>true</c> when it is</returns>
    public static bool IsDerivationI64(ReadOnlySpan<long> m)
    {
        CheckLength("m", 0, m.Length, 64);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* mP = m)
        {
            code = Native.IsDerivationI64(mP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Tests whether a matrix is a automorphism of the octonions. The exact (whole numbers) form.</summary>
    /// <param name="m">the matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns><c>true</c> when it is</returns>
    public static bool IsAutomorphismI64(ReadOnlySpan<long> m)
    {
        CheckLength("m", 0, m.Length, 64);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* mP = m)
        {
            code = Native.IsAutomorphismI64(mP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives the 14 derivation matrices that span the derivation algebra. The exact (whole numbers) form.</summary>
    /// <returns>14 matrices, each 64 numbers row by row</returns>
    public static long[][] DerivationBasisI64()
    {
        var output = new long[896];
        var d = default(Detail);
        int code;
        fixed (long* oP = output)
        {
            code = Native.DerivationBasisI64(oP, &d);
        }

        Check(code, in d);
        var rows = new long[14][];
        for (var r = 0; r < 14; r++)
        {
            rows[r] = output.AsSpan(r * 64, 64).ToArray();
        }

        return rows;
    }

    /// <summary>Gives the automorphism matrix of a triple of octonions. The exact (whole numbers) form.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <returns>the matrix of 8 by 8: 64 numbers row by row</returns>
    public static long[] AutomorphismFromTripleI64(ReadOnlySpan<long> u)
    {
        CheckLength("u", 0, u.Length, 24);
        var output = new long[64];
        var d = default(Detail);
        int code;
        fixed (long* uP = u)
        fixed (long* oP = output)
        {
            code = Native.AutomorphismFromTripleI64(uP, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the three triality matrices of a triple of octonions. The exact (whole numbers) form.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <returns>3 matrices, each 64 numbers row by row</returns>
    public static long[][] TrialityMatricesI64(ReadOnlySpan<long> u)
    {
        CheckLength("u", 0, u.Length, 24);
        var output = new long[192];
        var d = default(Detail);
        int code;
        fixed (long* uP = u)
        fixed (long* oP = output)
        {
            code = Native.TrialityMatricesI64(uP, oP, &d);
        }

        Check(code, in d);
        var rows = new long[3][];
        for (var r = 0; r < 3; r++)
        {
            rows[r] = output.AsSpan(r * 64, 64).ToArray();
        }

        return rows;
    }

    /// <summary>Tests the triality identity for a triple and two octonions. The exact (whole numbers) form.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <param name="x">the first octonion: 8 numbers</param>
    /// <param name="y">the second octonion: 8 numbers</param>
    /// <returns><c>true</c> when the identity holds</returns>
    public static bool TrialityIdentityHoldsI64(ReadOnlySpan<long> u, ReadOnlySpan<long> x, ReadOnlySpan<long> y)
    {
        CheckLength("u", 0, u.Length, 24);
        CheckLength("x", 1, x.Length, 8);
        CheckLength("y", 2, y.Length, 8);
        var flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* uP = u)
        fixed (long* xP = x)
        fixed (long* yP = y)
        {
            code = Native.TrialityIdentityHoldsI64(uP, xP, yP, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives how far a matrix is from a derivation of the octonions.</summary>
    /// <param name="m">the matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns>the defect, 0 for an exact derivation</returns>
    public static double DerivationDefect(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        double output = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.DerivationDefect(mP, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives how far a matrix is from a automorphism of the octonions.</summary>
    /// <param name="m">the matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns>the defect, 0 for an exact automorphism</returns>
    public static double AutomorphismDefect(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        double output = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.AutomorphismDefect(mP, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the automorphism matrix of a triple of octonions that is near a valid triple.</summary>
    /// <param name="u">the triple: 24 numbers</param>
    /// <param name="tol">the tolerance, above 0</param>
    /// <returns>the matrix of 8 by 8, 64 numbers row by row</returns>
    public static double[] AutomorphismFromTripleFloat(ReadOnlySpan<double> u, double tol)
    {
        CheckLength("u", 0, u.Length, 24);
        var output = new double[64];
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* oP = output)
        {
            code = Native.AutomorphismFromTripleFloat(uP, tol, oP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the exponential of a derivation matrix.</summary>
    /// <param name="d0">the derivation matrix of 8 by 8: 64 numbers row by row</param>
    /// <returns>the matrix and its defect</returns>
    public static (double[] Matrix, double Defect) ExpDerivation(ReadOnlySpan<double> d0)
    {
        CheckLength("d", 0, d0.Length, 64);
        var output = new double[64];
        double defect = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = d0)
        fixed (double* oP = output)
        {
            code = Native.ExpDerivation(mP, oP, &defect, &d);
        }

        Check(code, in d);
        return (output, defect);
    }
}
