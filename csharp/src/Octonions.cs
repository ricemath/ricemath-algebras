// Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries. Every method calls
// the C library (capi/include/ricemath_algebras_octonion.h). An integral element is a long[] of DOUBLED
// coordinates (the value 1/2 is the number 1): 4 numbers for a Hurwitz quaternion, 8 for an integral octonion.
using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

/// <summary>The side of a zero divisor test or of an annihilator.</summary>
public enum Side
{
    /// <summary>The element multiplies from the left.</summary>
    Left = 0,

    /// <summary>The element multiplies from the right.</summary>
    Right = 1,
}

/// <summary>The result of a division with remainder of integral quaternions or octonions.</summary>
/// <param name="Quotient">The quotient (doubled coordinates).</param>
/// <param name="Remainder">The remainder (doubled coordinates); its norm is smaller than the norm of the divisor.</param>
public sealed record DivRem(long[] Quotient, long[] Remainder);

/// <summary>The exponential of a derivation of the octonions.</summary>
/// <param name="Matrix">The matrix of 8 by 8, row by row (64 numbers).</param>
/// <param name="Defect">The size of the failure of the automorphism rule (no unit).</param>
public sealed record ExpDerivation(double[] Matrix, double Defect);

public static unsafe partial class Algebras
{
    [UnmanagedCallersOnly(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    private static void Collect(long* element, nint ctx)
    {
        var state = (Collector)GCHandle.FromIntPtr(ctx).Target!;
        state.Rows.Add(new ReadOnlySpan<long>(element, state.Dim).ToArray());
    }

    private sealed class Collector(int dim)
    {
        internal readonly int Dim = dim;
        internal readonly List<long[]> Rows = [];
    }

    private static long[][] ListAll(nuint order, ulong n, int dim, bool hurwitz)
    {
        var state = new Collector(dim);
        var handle = GCHandle.Alloc(state);
        try
        {
            var d = default(Detail);
            ulong count = hurwitz ? HurwitzCount(n) : OctonionCount(n);
            if (count > 5_000_000UL)
            {
                throw new AlgebrasException(ErrorKind.NoValue, 0, "n", "too many elements to list");
            }

            nint cb = (nint)(delegate* unmanaged[Cdecl]<long*, nint, void>)&Collect;
            int code = hurwitz
                ? Native.HurwitzForEach(n, cb, GCHandle.ToIntPtr(handle), &d)
                : Native.OctonionForEach(order, n, cb, GCHandle.ToIntPtr(handle), &d);
            Check(code, in d);
        }
        finally
        {
            handle.Free();
        }

        return [.. state.Rows];
    }

    /// <summary>Lists the Hurwitz quaternions of norm n or less. At most 5 000 000 are listed.</summary>
    /// <param name="n">The largest norm.</param>
    /// <returns>All of them, each 4 numbers (doubled coordinates).</returns>
    public static long[][] HurwitzForEach(ulong n)
    {
        return ListAll(0, n, 4, true);
    }

    /// <summary>Lists the integral octonions of norm n or less. At most 5 000 000 are listed.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="n">The largest norm.</param>
    /// <returns>All of them, each 8 numbers (doubled coordinates).</returns>
    public static long[][] OctonionForEach(nuint order, ulong n)
    {
        return ListAll(order, n, 8, false);
    }

    private static void ZeroDivisorArguments(ReadOnlySpan<sbyte> sig, int vLength, out int dim, out nuint workLength)
    {
        dim = 1 << Math.Min(sig.Length, 7);
        CheckLength("v", 2, vLength, dim);
        workLength = (nuint)ZeroDivisorWorkLen((nuint)sig.Length);
    }

    /// <summary>Tests whether v is a zero divisor on the given side.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="side">The side.</param>
    /// <param name="v">An element of 2^n whole numbers.</param>
    /// <returns>True when v is a zero divisor.</returns>
    public static bool IsZeroDivisorIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<long> v)
    {
        ZeroDivisorArguments(sig, v.Length, out _, out var wl);
        var work = new long[(int)wl + 1];
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (long* vp = v)
        fixed (long* wp = work)
        {
            code = Native.IsZeroDivisorIn(Nz(sp), (nuint)sig.Length, (int)side, Nz(vp), (nuint)v.Length, wp, wl, &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Tests a float element for a zero divisor.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="side">The side.</param>
    /// <param name="v">An element of 2^n numbers.</param>
    /// <returns>True or false, or null when the float test cannot decide.</returns>
    public static bool? IsZeroDivisorFloatIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<double> v)
    {
        ZeroDivisorArguments(sig, v.Length, out _, out var wl);
        var work = new double[(int)wl + 1];
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (double* vp = v)
        fixed (double* wp = work)
        {
            code = Native.IsZeroDivisorFloatIn(Nz(sp), (nuint)sig.Length, (int)side, Nz(vp), (nuint)v.Length, wp, wl, &flag, &d);
        }

        Check(code, in d);
        return flag == 2 ? null : flag != 0;
    }

    /// <summary>Gives the basis of the annihilator of v.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="side">The side.</param>
    /// <param name="v">An element of 2^n whole numbers.</param>
    /// <returns>The basis vectors, one in each row.</returns>
    public static long[][] AnnihilatorIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<long> v)
    {
        ZeroDivisorArguments(sig, v.Length, out var dim, out var wl);
        var work = new long[(int)wl + 1];
        var output = new long[(dim * dim) + 1];
        nuint count = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (long* vp = v)
        fixed (long* wp = work)
        fixed (long* op = output)
        {
            code = Native.AnnihilatorIn(Nz(sp), (nuint)sig.Length, (int)side, Nz(vp), (nuint)v.Length, wp, wl, op, (nuint)(dim * dim), &count, &d);
        }

        Check(code, in d);
        var rows = new long[(int)count][];
        for (int i = 0; i < rows.Length; i++)
        {
            rows[i] = output.AsSpan(i * dim, dim).ToArray();
        }

        return rows;
    }

    /// <summary>Gives the basis of the annihilator of a float v.</summary>
    /// <param name="sig">The gamma values of the algebra: at most 6 values, each -1, 0 or 1.</param>
    /// <param name="side">The side.</param>
    /// <param name="v">An element of 2^n numbers.</param>
    /// <returns>The basis vectors, one in each row.</returns>
    public static double[][] AnnihilatorFloatIn(ReadOnlySpan<sbyte> sig, Side side, ReadOnlySpan<double> v)
    {
        ZeroDivisorArguments(sig, v.Length, out var dim, out var wl);
        var work = new double[(int)wl + 1];
        var output = new double[(dim * dim) + 1];
        nuint count = 0;
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (double* vp = v)
        fixed (double* wp = work)
        fixed (double* op = output)
        {
            code = Native.AnnihilatorFloatIn(Nz(sp), (nuint)sig.Length, (int)side, Nz(vp), (nuint)v.Length, wp, wl, op, (nuint)(dim * dim), &count, &d);
        }

        Check(code, in d);
        var rows = new double[(int)count][];
        for (int i = 0; i < rows.Length; i++)
        {
            rows[i] = output.AsSpan(i * dim, dim).ToArray();
        }

        return rows;
    }

    /// <summary>Counts the two-term zero divisors of the dimension 2^levels.</summary>
    /// <param name="levels">The number of gamma values.</param>
    /// <returns>The number of elements and the number of planes.</returns>
    public static (ulong Elements, ulong Planes) TwoTermZeroDivisorCount(nuint levels)
    {
        nuint elements = 0;
        nuint planes = 0;
        var d = default(Detail);
        int code = Native.TwoTermZeroDivisorCount(levels, &elements, &planes, &d);
        Check(code, in d);
        return (elements, planes);
    }

    /// <summary>Lists the planes of the two-term zero divisors of the dimension 2^levels.</summary>
    /// <param name="levels">The number of gamma values.</param>
    /// <returns>The planes, each a pair of indices.</returns>
    public static byte[][] TwoTermZeroDivisorPlanes(nuint levels)
    {
        var planes = (int)TwoTermZeroDivisorCount(levels).Planes;
        var output = new byte[(2 * planes) + 2];
        nuint count = 0;
        var d = default(Detail);
        int code;
        fixed (byte* op = output)
        {
            code = Native.TwoTermZeroDivisorPlanes(levels, op, (nuint)planes, &count, &d);
        }

        Check(code, in d);
        var rows = new byte[planes][];
        for (int i = 0; i < planes; i++)
        {
            rows[i] = [output[2 * i], output[(2 * i) + 1]];
        }

        return rows;
    }

    /// <summary>Tests whether x is a Hurwitz quaternion.</summary>
    /// <param name="x">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>True when x is one.</returns>
    public static bool IsHurwitz(ReadOnlySpan<long> x)
    {
        CheckLength("x", 0, x.Length, 4);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* xP = x)
        {
            code = Native.IsHurwitz(Nz(xP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Multiplies two Hurwitz quaternions.</summary>
    /// <param name="a">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <param name="b">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The product, 4 numbers.</returns>
    public static long[] HurwitzMul(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* outputP = output)
        {
            code = Native.HurwitzMul(Nz(aP), Nz(bP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the norm of a Hurwitz quaternion.</summary>
    /// <param name="a">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The norm, a whole number (no unit).</returns>
    public static long HurwitzNorm(ReadOnlySpan<long> a)
    {
        CheckLength("a", 0, a.Length, 4);
        long output = 0;
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        {
            code = Native.HurwitzNorm(Nz(aP), &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Counts the Hurwitz quaternions of norm n or less.</summary>
    /// <param name="n">The largest norm.</param>
    /// <returns>How many Hurwitz quaternions have norm n or less.</returns>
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

    /// <summary>Gives a unit of the Hurwitz quaternions by index.</summary>
    /// <param name="index">The index of the unit, 0 or more.</param>
    /// <returns>The unit, 4 numbers.</returns>
    public static long[] HurwitzUnit(nuint index)
    {
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* outputP = output)
        {
            code = Native.HurwitzUnit(index, outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the Hurwitz quaternion that is nearest to p.</summary>
    /// <param name="p">A point: 4 numbers (true coordinates).</param>
    /// <returns>The nearest Hurwitz quaternion, 4 numbers.</returns>
    public static long[] HurwitzNearest(ReadOnlySpan<double> p)
    {
        CheckLength("p", 0, p.Length, 4);
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (double* pP = p)
        fixed (long* outputP = output)
        {
            code = Native.HurwitzNearest(Nz(pP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the Hurwitz quaternion that is nearest to num/den.</summary>
    /// <param name="num">The numerators, 4 numbers.</param>
    /// <param name="den">The denominators, 4 numbers.</param>
    /// <returns>The nearest Hurwitz quaternion, 4 numbers.</returns>
    public static long[] HurwitzNearestExact(ReadOnlySpan<long> num, ReadOnlySpan<long> den)
    {
        CheckLength("num", 0, num.Length, 4);
        CheckLength("den", 1, den.Length, 4);
        var output = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* numP = num)
        fixed (long* denP = den)
        fixed (long* outputP = output)
        {
            code = Native.HurwitzNearestExact(Nz(numP), Nz(denP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Divides with remainder on the right: a = q b + r.</summary>
    /// <param name="a">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <param name="b">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The quotient and the remainder; the remainder has a smaller norm than b.</returns>
    public static DivRem HurwitzDivRemRight(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var quotient = new long[4];
        var remainder = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* quotientP = quotient)
        fixed (long* remainderP = remainder)
        {
            code = Native.HurwitzDivRemRight(Nz(aP), Nz(bP), quotientP, remainderP, &d);
        }

        Check(code, in d);
        return new DivRem(quotient, remainder);
    }

    /// <summary>Divides with remainder on the left: a = b q + r.</summary>
    /// <param name="a">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <param name="b">A Hurwitz quaternion: 4 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The quotient and the remainder; the remainder has a smaller norm than b.</returns>
    public static DivRem HurwitzDivRemLeft(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 4);
        CheckLength("b", 1, b.Length, 4);
        var quotient = new long[4];
        var remainder = new long[4];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* quotientP = quotient)
        fixed (long* remainderP = remainder)
        {
            code = Native.HurwitzDivRemLeft(Nz(aP), Nz(bP), quotientP, remainderP, &d);
        }

        Check(code, in d);
        return new DivRem(quotient, remainder);
    }

    /// <summary>Tests whether x is a integral octonion.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="x">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>True when x is one.</returns>
    public static bool IsIntegralOctonion(nuint order, ReadOnlySpan<long> x)
    {
        CheckLength("x", 1, x.Length, 8);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* xP = x)
        {
            code = Native.IsIntegralOctonion(order, Nz(xP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Multiplies two integral octonions.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <param name="b">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The product, 8 numbers.</returns>
    public static long[] IntegralOctonionMul(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 1, a.Length, 8);
        CheckLength("b", 2, b.Length, 8);
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* outputP = output)
        {
            code = Native.IntegralOctonionMul(order, Nz(aP), Nz(bP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the norm of a integral octonion.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The norm, a whole number (no unit).</returns>
    public static long OctonionNorm(nuint order, ReadOnlySpan<long> a)
    {
        CheckLength("a", 1, a.Length, 8);
        long output = 0;
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        {
            code = Native.OctonionNorm(order, Nz(aP), &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Counts the integral octonions of norm n or less.</summary>
    /// <param name="n">The largest norm.</param>
    /// <returns>How many integral octonions have norm n or less.</returns>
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

    /// <summary>Gives a unit of the integral octonions by index.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="index">The index of the unit, 0 or more.</param>
    /// <returns>The unit, 8 numbers.</returns>
    public static long[] OctonionUnit(nuint order, nuint index)
    {
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* outputP = output)
        {
            code = Native.OctonionUnit(order, index, outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the integral octonion that is nearest to p.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="p">A point: 8 numbers (true coordinates).</param>
    /// <returns>The nearest integral octonion, 8 numbers.</returns>
    public static long[] OctonionNearest(nuint order, ReadOnlySpan<double> p)
    {
        CheckLength("p", 1, p.Length, 8);
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (double* pP = p)
        fixed (long* outputP = output)
        {
            code = Native.OctonionNearest(order, Nz(pP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the integral octonion that is nearest to num/den.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="num">The numerators, 8 numbers.</param>
    /// <param name="den">The denominators, 8 numbers.</param>
    /// <returns>The nearest integral octonion, 8 numbers.</returns>
    public static long[] OctonionNearestExact(nuint order, ReadOnlySpan<long> num, ReadOnlySpan<long> den)
    {
        CheckLength("num", 1, num.Length, 8);
        CheckLength("den", 2, den.Length, 8);
        var output = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* numP = num)
        fixed (long* denP = den)
        fixed (long* outputP = output)
        {
            code = Native.OctonionNearestExact(order, Nz(numP), Nz(denP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Divides with remainder on the right: a = q b + r.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <param name="b">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The quotient and the remainder; the remainder has a smaller norm than b.</returns>
    public static DivRem OctonionDivRemRight(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 1, a.Length, 8);
        CheckLength("b", 2, b.Length, 8);
        var quotient = new long[8];
        var remainder = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* quotientP = quotient)
        fixed (long* remainderP = remainder)
        {
            code = Native.OctonionDivRemRight(order, Nz(aP), Nz(bP), quotientP, remainderP, &d);
        }

        Check(code, in d);
        return new DivRem(quotient, remainder);
    }

    /// <summary>Divides with remainder on the left: a = b q + r.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <param name="b">A integral octonion: 8 numbers, doubled coordinates (the value 1/2 is the number 1).</param>
    /// <returns>The quotient and the remainder; the remainder has a smaller norm than b.</returns>
    public static DivRem OctonionDivRemLeft(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 1, a.Length, 8);
        CheckLength("b", 2, b.Length, 8);
        var quotient = new long[8];
        var remainder = new long[8];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* quotientP = quotient)
        fixed (long* remainderP = remainder)
        {
            code = Native.OctonionDivRemLeft(order, Nz(aP), Nz(bP), quotientP, remainderP, &d);
        }

        Check(code, in d);
        return new DivRem(quotient, remainder);
    }

    /// <summary>Gives the length of the work array of the zero divisor functions.</summary>
    /// <param name="levels">The number of gamma values.</param>
    /// <returns>The length of the work array.</returns>
    public static ulong ZeroDivisorWorkLen(nuint levels)
    {
        ulong output = 0;
        var d = default(Detail);
        int code;
        {
            code = Native.ZeroDivisorWorkLen(levels, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the four angles between the annihilators of two zero divisors of dimension 16.</summary>
    /// <param name="v">A zero divisor of dimension 16: 16 numbers.</param>
    /// <param name="u">A zero divisor of dimension 16: 16 numbers.</param>
    /// <returns>Four angles, in radians.</returns>
    public static double[] AnnihilatorAngles(ReadOnlySpan<double> v, ReadOnlySpan<double> u)
    {
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* vP = v)
        fixed (double* uP = u)
        fixed (double* outputP = output)
        {
            code = Native.AnnihilatorAngles(Nz(vP), (nuint)v.Length, Nz(uP), (nuint)u.Length, outputP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Builds a zero divisor of dimension 16 from two orthonormal imaginary octonions.</summary>
    /// <param name="a">7 numbers, a unit vector.</param>
    /// <param name="b">7 numbers, a unit vector orthogonal to a.</param>
    /// <returns>The zero divisor of dimension 16, 16 numbers.</returns>
    public static double[] ZeroDivisorFromOctonions(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[16];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* outputP = output)
        {
            code = Native.ZeroDivisorFromOctonions(Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, outputP, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the derivation of the octonions that is made by a and b.</summary>
    /// <param name="a">8 numbers.</param>
    /// <param name="b">8 numbers.</param>
    /// <returns>The derivation matrix, 64 numbers.</returns>
    public static double[] DerivationMatrix(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        CheckLength("a", 0, a.Length, 8);
        CheckLength("b", 1, b.Length, 8);
        var output = new double[64];
        var d = default(Detail);
        int code;
        fixed (double* aP = a)
        fixed (double* bP = b)
        fixed (double* outputP = output)
        {
            code = Native.DerivationMatrix(Nz(aP), Nz(bP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests whether a matrix is a derivation of the octonions.</summary>
    /// <param name="m">A matrix of 8 by 8, row by row: 64 numbers.</param>
    /// <returns>True when m is a derivation.</returns>
    public static bool IsDerivation(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.IsDerivation(Nz(mP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Tests whether a matrix is an automorphism of the octonions.</summary>
    /// <param name="m">A matrix of 8 by 8, row by row: 64 numbers.</param>
    /// <returns>True when m is an automorphism.</returns>
    public static bool IsAutomorphism(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.IsAutomorphism(Nz(mP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives a basis of the derivations of the octonions.</summary>
    /// <returns>The 14 derivation matrices, 64 numbers each, one after the other.</returns>
    public static double[] DerivationBasis()
    {
        var output = new double[896];
        var d = default(Detail);
        int code;
        fixed (double* outputP = output)
        {
            code = Native.DerivationBasis(outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the automorphism of a triple.</summary>
    /// <param name="u">8 numbers.</param>
    /// <returns>The automorphism matrix, 64 numbers.</returns>
    public static double[] AutomorphismFromTriple(ReadOnlySpan<double> u)
    {
        CheckLength("u", 0, u.Length, 8);
        var output = new double[64];
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* outputP = output)
        {
            code = Native.AutomorphismFromTriple(Nz(uP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the three matrices of the triality of u.</summary>
    /// <param name="u">8 numbers.</param>
    /// <returns>The three triality matrices, 64 numbers each, one after the other.</returns>
    public static double[] TrialityMatrices(ReadOnlySpan<double> u)
    {
        CheckLength("u", 0, u.Length, 8);
        var output = new double[192];
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* outputP = output)
        {
            code = Native.TrialityMatrices(Nz(uP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests the triality identity for u, x and y.</summary>
    /// <param name="u">8 numbers.</param>
    /// <param name="x">8 numbers.</param>
    /// <param name="y">8 numbers.</param>
    /// <returns>True when the identity holds.</returns>
    public static bool TrialityIdentityHolds(ReadOnlySpan<double> u, ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        CheckLength("u", 0, u.Length, 8);
        CheckLength("x", 1, x.Length, 8);
        CheckLength("y", 2, y.Length, 8);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* xP = x)
        fixed (double* yP = y)
        {
            code = Native.TrialityIdentityHolds(Nz(uP), Nz(xP), Nz(yP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives the derivation of the octonions that is made by a and b.</summary>
    /// <param name="a">8 numbers.</param>
    /// <param name="b">8 numbers.</param>
    /// <returns>The derivation matrix, 64 numbers.</returns>
    public static long[] DerivationMatrixI64(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        CheckLength("a", 0, a.Length, 8);
        CheckLength("b", 1, b.Length, 8);
        var output = new long[64];
        var d = default(Detail);
        int code;
        fixed (long* aP = a)
        fixed (long* bP = b)
        fixed (long* outputP = output)
        {
            code = Native.DerivationMatrixI64(Nz(aP), Nz(bP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests whether a matrix is a derivation of the octonions.</summary>
    /// <param name="m">A matrix of 8 by 8, row by row: 64 numbers.</param>
    /// <returns>True when m is a derivation.</returns>
    public static bool IsDerivationI64(ReadOnlySpan<long> m)
    {
        CheckLength("m", 0, m.Length, 64);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* mP = m)
        {
            code = Native.IsDerivationI64(Nz(mP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Tests whether a matrix is an automorphism of the octonions.</summary>
    /// <param name="m">A matrix of 8 by 8, row by row: 64 numbers.</param>
    /// <returns>True when m is an automorphism.</returns>
    public static bool IsAutomorphismI64(ReadOnlySpan<long> m)
    {
        CheckLength("m", 0, m.Length, 64);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* mP = m)
        {
            code = Native.IsAutomorphismI64(Nz(mP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives a basis of the derivations of the octonions.</summary>
    /// <returns>The 14 derivation matrices, 64 numbers each, one after the other.</returns>
    public static long[] DerivationBasisI64()
    {
        var output = new long[896];
        var d = default(Detail);
        int code;
        fixed (long* outputP = output)
        {
            code = Native.DerivationBasisI64(outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the automorphism of a triple.</summary>
    /// <param name="u">8 numbers.</param>
    /// <returns>The automorphism matrix, 64 numbers.</returns>
    public static long[] AutomorphismFromTripleI64(ReadOnlySpan<long> u)
    {
        CheckLength("u", 0, u.Length, 8);
        var output = new long[64];
        var d = default(Detail);
        int code;
        fixed (long* uP = u)
        fixed (long* outputP = output)
        {
            code = Native.AutomorphismFromTripleI64(Nz(uP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the three matrices of the triality of u.</summary>
    /// <param name="u">8 numbers.</param>
    /// <returns>The three triality matrices, 64 numbers each, one after the other.</returns>
    public static long[] TrialityMatricesI64(ReadOnlySpan<long> u)
    {
        CheckLength("u", 0, u.Length, 8);
        var output = new long[192];
        var d = default(Detail);
        int code;
        fixed (long* uP = u)
        fixed (long* outputP = output)
        {
            code = Native.TrialityMatricesI64(Nz(uP), outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Tests the triality identity for u, x and y.</summary>
    /// <param name="u">8 numbers.</param>
    /// <param name="x">8 numbers.</param>
    /// <param name="y">8 numbers.</param>
    /// <returns>True when the identity holds.</returns>
    public static bool TrialityIdentityHoldsI64(ReadOnlySpan<long> u, ReadOnlySpan<long> x, ReadOnlySpan<long> y)
    {
        CheckLength("u", 0, u.Length, 8);
        CheckLength("x", 1, x.Length, 8);
        CheckLength("y", 2, y.Length, 8);
        int flag = 0;
        var d = default(Detail);
        int code;
        fixed (long* uP = u)
        fixed (long* xP = x)
        fixed (long* yP = y)
        {
            code = Native.TrialityIdentityHoldsI64(Nz(uP), Nz(xP), Nz(yP), &flag, &d);
        }

        Check(code, in d);
        return flag != 0;
    }

    /// <summary>Gives the size of the failure of the derivation rule.</summary>
    /// <param name="m">A matrix of 8 by 8, row by row: 64 numbers.</param>
    /// <returns>The defect (no unit).</returns>
    public static double DerivationDefect(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        double output = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.DerivationDefect(Nz(mP), &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the size of the failure of the automorphism rule.</summary>
    /// <param name="m">A matrix of 8 by 8, row by row: 64 numbers.</param>
    /// <returns>The defect (no unit).</returns>
    public static double AutomorphismDefect(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 64);
        double output = 0;
        var d = default(Detail);
        int code;
        fixed (double* mP = m)
        {
            code = Native.AutomorphismDefect(Nz(mP), &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the automorphism of a float triple.</summary>
    /// <param name="u">8 numbers.</param>
    /// <param name="tol">The tolerance.</param>
    /// <returns>The automorphism matrix, 64 numbers.</returns>
    public static double[] AutomorphismFromTripleFloat(ReadOnlySpan<double> u, double tol)
    {
        CheckLength("u", 0, u.Length, 8);
        var output = new double[64];
        var d = default(Detail);
        int code;
        fixed (double* uP = u)
        fixed (double* outputP = output)
        {
            code = Native.AutomorphismFromTripleFloat(Nz(uP), tol, outputP, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the exponential of a derivation.</summary>
    /// <param name="derivation">A derivation matrix, 64 numbers.</param>
    /// <returns>The exponential matrix and its defect.</returns>
    public static ExpDerivation ExpDerivation(ReadOnlySpan<double> derivation)
    {
        CheckLength("derivation", 0, derivation.Length, 64);
        var matrix = new double[64];
        double defect = 0;
        var d = default(Detail);
        int code;
        fixed (double* derivationP = derivation)
        fixed (double* matrixP = matrix)
        {
            code = Native.ExpDerivation(Nz(derivationP), matrixP, &defect, &d);
        }

        Check(code, in d);
        return new ExpDerivation(matrix, defect);
    }
}
