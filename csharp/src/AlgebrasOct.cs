using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

/// <summary>The quotient and the remainder of a division with remainder of integral elements, in doubled coordinates.</summary>
/// <param name="Quotient">The quotient.</param>
/// <param name="Remainder">The remainder.</param>
public sealed record DivRem(long[] Quotient, long[] Remainder);

/// <summary>The exponential of a derivation matrix and its defect.</summary>
/// <param name="Matrix">The matrix of 8 by 8, 64 numbers row by row.</param>
/// <param name="Defect">How far the matrix is from an automorphism.</param>
public sealed record ExpDerivationResult(double[] Matrix, double Defect);

/// <summary>Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries.</summary>
public static unsafe partial class Algebras
{
    private static void Len<T>(ReadOnlySpan<T> v, string name, int position, int n) => CheckLength(name, position, v.Length, n);

    private static int ZdDim(ReadOnlySpan<sbyte> sig)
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

    private static long[][] Rows(long[] flat, int dim, int count)
    {
        var rows = new long[count][];
        for (var i = 0; i < count; i++)
        {
            rows[i] = flat.AsSpan(i * dim, dim).ToArray();
        }

        return rows;
    }

    private static double[][] RowsF(double[] flat, int dim, int count)
    {
        var rows = new double[count][];
        for (var i = 0; i < count; i++)
        {
            rows[i] = flat.AsSpan(i * dim, dim).ToArray();
        }

        return rows;
    }

    private static bool Flag(int code, in Detail d, int flag)
    {
        Check(code, in d);
        return flag != 0;
    }

    private static long[] Fill(int n, Func<long[], int> call)
    {
        var o = new long[n];
        Check(call(o), default);
        return o;
    }

    /// <summary>Tests whether the element is a Hurwitz quaternion.</summary>
    /// <param name="x">The 4 doubled coordinates of the element (the value 1/2 is the number 1).</param>
    /// <returns>True when it is.</returns>
    public static bool IsHurwitz(ReadOnlySpan<long> x)
    {
        Len(x, "x", 0, 4);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (long* xp = x)
        {
            code = Native.IsHurwitz(xp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Multiplies two Hurwitz quaternions.</summary>
    /// <param name="a">The first factor, 4 doubled coordinates.</param>
    /// <param name="b">The second factor, 4 doubled coordinates.</param>
    /// <returns>The product, in the same form.</returns>
    public static long[] HurwitzMul(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        Len(a, "a", 0, 4);
        Len(b, "b", 1, 4);
        var o = new long[4];
        var det = default(Detail);
        int code;
        fixed (long* ap = a)
        fixed (long* bp = b)
        fixed (long* op = o)
        {
            code = Native.HurwitzMul(ap, bp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the norm of a Hurwitz quaternion, as the library defines it for doubled coordinates.</summary>
    /// <param name="a">The 4 doubled coordinates.</param>
    /// <returns>The norm.</returns>
    public static long HurwitzNorm(ReadOnlySpan<long> a)
    {
        Len(a, "a", 0, 4);
        var det = default(Detail);
        long o = 0;
        int code;
        fixed (long* ap = a)
        {
            code = Native.HurwitzNorm(ap, &o, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Counts the Hurwitz quaternions of norm n.</summary>
    /// <param name="n">The norm, a whole number from 0.</param>
    /// <returns>The number of elements.</returns>
    public static ulong HurwitzCount(ulong n)
    {
        var det = default(Detail);
        ulong o = 0;
        var code = Native.HurwitzCount(n, &o, &det);
        Check(code, in det);
        return o;
    }

    /// <summary>Counts the integral octonions of norm n.</summary>
    /// <param name="n">The norm, a whole number from 0.</param>
    /// <returns>The number of elements.</returns>
    public static ulong OctonionCount(ulong n)
    {
        var det = default(Detail);
        ulong o = 0;
        var code = Native.OctonionCount(n, &o, &det);
        Check(code, in det);
        return o;
    }

    private sealed class Collector(int dim)
    {
        public readonly List<long[]> Rows = [];
        public readonly int Dim = dim;
    }

    [UnmanagedCallersOnly]
    private static void Collect(long* element, void* ctx)
    {
        var c = (Collector)GCHandle.FromIntPtr((nint)ctx).Target!;
        c.Rows.Add(new ReadOnlySpan<long>(element, c.Dim).ToArray());
    }

    /// <summary>Lists the Hurwitz quaternions of norm n. The list is held in memory: the library bounds n.</summary>
    /// <param name="n">The norm, a whole number from 0.</param>
    /// <returns>The elements, each of 4 doubled coordinates.</returns>
    public static long[][] HurwitzForEach(ulong n)
    {
        var c = new Collector(4);
        var h = GCHandle.Alloc(c);
        try
        {
            var det = default(Detail);
            var code = Native.HurwitzForEach(n, &Collect, (void*)GCHandle.ToIntPtr(h), &det);
            Check(code, in det);
        }
        finally
        {
            h.Free();
        }

        return [.. c.Rows];
    }

    /// <summary>Lists the integral octonions of norm n. The list is held in memory: the library bounds n.</summary>
    /// <param name="order">The order of the integral octonions (a whole number, checked by the library).</param>
    /// <param name="n">The norm, a whole number from 0.</param>
    /// <returns>The elements, each of 8 doubled coordinates.</returns>
    public static long[][] OctonionForEach(nuint order, ulong n)
    {
        var c = new Collector(8);
        var h = GCHandle.Alloc(c);
        try
        {
            var det = default(Detail);
            var code = Native.OctonionForEach(order, n, &Collect, (void*)GCHandle.ToIntPtr(h), &det);
            Check(code, in det);
        }
        finally
        {
            h.Free();
        }

        return [.. c.Rows];
    }

    /// <summary>Gives a Hurwitz quaternion of norm 1 by its index.</summary>
    /// <param name="index">The index of the unit, from 0.</param>
    /// <returns>The unit.</returns>
    public static long[] HurwitzUnit(nuint index)
    {
        var o = new long[4];
        var det = default(Detail);
        int code;
        fixed (long* op = o)
        {
            code = Native.HurwitzUnit(index, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives a integral octonion of norm 1 by its index.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="index">The index of the unit, from 0.</param>
    /// <returns>The unit.</returns>
    public static long[] OctonionUnit(nuint order, nuint index)
    {
        var o = new long[8];
        var det = default(Detail);
        int code;
        fixed (long* op = o)
        {
            code = Native.OctonionUnit(order, index, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the Hurwitz quaternion nearest to a point.</summary>
    /// <param name="p">The point: 4 real coordinates (not doubled).</param>
    /// <returns>The nearest element.</returns>
    public static long[] HurwitzNearest(ReadOnlySpan<double> p)
    {
        Len(p, "p", 0, 4);
        var o = new long[4];
        var det = default(Detail);
        int code;
        fixed (double* pp = p)
        fixed (long* op = o)
        {
            code = Native.HurwitzNearest(pp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the integral octonion nearest to a point.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="p">The point: 8 real coordinates (not doubled).</param>
    /// <returns>The nearest element.</returns>
    public static long[] OctonionNearest(nuint order, ReadOnlySpan<double> p)
    {
        Len(p, "p", 1, 8);
        var o = new long[8];
        var det = default(Detail);
        int code;
        fixed (double* pp = p)
        fixed (long* op = o)
        {
            code = Native.OctonionNearest(order, pp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the Hurwitz quaternion nearest to a point with exact rational coordinates, with no rounding.</summary>
    /// <param name="num">The 4 numerators.</param>
    /// <param name="den">The 4 denominators, each above 0.</param>
    /// <returns>The nearest element.</returns>
    public static long[] HurwitzNearestExact(ReadOnlySpan<long> num, ReadOnlySpan<long> den)
    {
        Len(num, "num", 0, 4);
        Len(den, "den", 1, 4);
        var o = new long[4];
        var det = default(Detail);
        int code;
        fixed (long* np = num)
        fixed (long* dp = den)
        fixed (long* op = o)
        {
            code = Native.HurwitzNearestExact(np, dp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the integral octonion nearest to a point with exact rational coordinates, with no rounding.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="num">The 8 numerators.</param>
    /// <param name="den">The 8 denominators, each above 0.</param>
    /// <returns>The nearest element.</returns>
    public static long[] OctonionNearestExact(nuint order, ReadOnlySpan<long> num, ReadOnlySpan<long> den)
    {
        Len(num, "num", 1, 8);
        Len(den, "den", 2, 8);
        var o = new long[8];
        var det = default(Detail);
        int code;
        fixed (long* np = num)
        fixed (long* dp = den)
        fixed (long* op = o)
        {
            code = Native.OctonionNearestExact(order, np, dp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    private static DivRem DivRemCall(int dim, int offset, ReadOnlySpan<long> a, ReadOnlySpan<long> b, Func<nint, nint, nint, nint, nint, int> call)
    {
        Len(a, "a", offset, dim);
        Len(b, "b", offset + 1, dim);
        var q = new long[dim];
        var r = new long[dim];
        int code;
        fixed (long* ap = a)
        fixed (long* bp = b)
        fixed (long* qp = q)
        fixed (long* rp = r)
        {
            code = call((nint)ap, (nint)bp, (nint)qp, (nint)rp, 0);
        }

        Check(code, default);
        return new DivRem(q, r);
    }

    /// <summary>Divides Hurwitz quaternions with remainder on the right: the remainder has a smaller norm than b.</summary>
    /// <param name="a">The dividend, 4 doubled coordinates.</param>
    /// <param name="b">The divisor, not zero, 4 doubled coordinates.</param>
    /// <returns>The quotient and the remainder.</returns>
    public static DivRem HurwitzDivRemRight(ReadOnlySpan<long> a, ReadOnlySpan<long> b) =>
        DivRemDetail(4, 0, a, b, (ap, bp, qp, rp, det) => Native.HurwitzDivRemRight(ap, bp, qp, rp, det));

    /// <summary>Divides Hurwitz quaternions with remainder on the left: the remainder has a smaller norm than b.</summary>
    /// <param name="a">The dividend, 4 doubled coordinates.</param>
    /// <param name="b">The divisor, not zero, 4 doubled coordinates.</param>
    /// <returns>The quotient and the remainder.</returns>
    public static DivRem HurwitzDivRemLeft(ReadOnlySpan<long> a, ReadOnlySpan<long> b) =>
        DivRemDetail(4, 0, a, b, (ap, bp, qp, rp, det) => Native.HurwitzDivRemLeft(ap, bp, qp, rp, det));

    /// <summary>Divides integral octonions with remainder on the right: the remainder has a smaller norm than b.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">The dividend, 8 doubled coordinates.</param>
    /// <param name="b">The divisor, not zero, 8 doubled coordinates.</param>
    /// <returns>The quotient and the remainder.</returns>
    public static DivRem OctonionDivRemRight(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b) =>
        DivRemDetail(8, 1, a, b, (ap, bp, qp, rp, det) => Native.OctonionDivRemRight(order, ap, bp, qp, rp, det));

    /// <summary>Divides integral octonions with remainder on the left: the remainder has a smaller norm than b.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">The dividend, 8 doubled coordinates.</param>
    /// <param name="b">The divisor, not zero, 8 doubled coordinates.</param>
    /// <returns>The quotient and the remainder.</returns>
    public static DivRem OctonionDivRemLeft(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b) =>
        DivRemDetail(8, 1, a, b, (ap, bp, qp, rp, det) => Native.OctonionDivRemLeft(order, ap, bp, qp, rp, det));
}
