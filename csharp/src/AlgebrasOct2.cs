namespace RiceMath.Algebras;

public static unsafe partial class Algebras
{
    /// <summary>Tests whether the element is an integral octonion.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="x">The 8 doubled coordinates.</param>
    /// <returns>True when it is.</returns>
    public static bool IsIntegralOctonion(nuint order, ReadOnlySpan<long> x)
    {
        Len(x, "x", 1, 8);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (long* xp = x)
        {
            code = Native.IsIntegralOctonion(order, xp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Multiplies two integral octonions.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">The first factor, 8 doubled coordinates.</param>
    /// <param name="b">The second factor, 8 doubled coordinates.</param>
    /// <returns>The product, in the same form.</returns>
    public static long[] IntegralOctonionMul(nuint order, ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        Len(a, "a", 1, 8);
        Len(b, "b", 2, 8);
        var o = new long[8];
        var det = default(Detail);
        int code;
        fixed (long* ap = a)
        fixed (long* bp = b)
        fixed (long* op = o)
        {
            code = Native.IntegralOctonionMul(order, ap, bp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the norm of an integral octonion, as the library defines it for doubled coordinates.</summary>
    /// <param name="order">The order of the integral octonions.</param>
    /// <param name="a">The 8 doubled coordinates.</param>
    /// <returns>The norm.</returns>
    public static long OctonionNorm(nuint order, ReadOnlySpan<long> a)
    {
        Len(a, "a", 1, 8);
        var det = default(Detail);
        long o = 0;
        int code;
        fixed (long* ap = a)
        {
            code = Native.OctonionNorm(order, ap, &o, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the length of the work buffer, in numbers, for the zero divisors of a number of doubling levels.</summary>
    /// <param name="levels">The number of doubling levels, at most 6.</param>
    /// <returns>The length.</returns>
    public static nuint ZeroDivisorWorkLen(nuint levels)
    {
        var det = default(Detail);
        nuint o = 0;
        var code = Native.ZeroDivisorWorkLen(levels, &o, &det);
        Check(code, in det);
        return o;
    }

    /// <summary>Tests whether an integer element is a zero divisor of the algebra on the given side.</summary>
    /// <param name="sig">The gamma values: at most 6, each -1, 0 or 1.</param>
    /// <param name="side">"left" or "right".</param>
    /// <param name="v">The coordinates: 2 to the power of the length of sig values.</param>
    /// <returns>True when it is a zero divisor.</returns>
    public static bool IsZeroDivisorIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<long> v)
    {
        var dim = ZdDim(sig);
        var sc = SideCode(side);
        Len(v, "v", 2, dim);
        var work = new long[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (sbyte* sp = sig)
        fixed (long* vp = v)
        fixed (long* wp = work)
        {
            code = Native.IsZeroDivisorIn(Nz(sp), (nuint)sig.Length, sc, vp, (nuint)dim, wp, (nuint)work.Length - 1, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Tests whether a float element is a zero divisor of the algebra on the given side.</summary>
    /// <param name="sig">The gamma values: at most 6, each -1, 0 or 1.</param>
    /// <param name="side">"left" or "right".</param>
    /// <param name="v">The coordinates: 2 to the power of the length of sig values.</param>
    /// <returns>True, false, or null when the library cannot decide.</returns>
    public static bool? IsZeroDivisorFloatIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<double> v)
    {
        var dim = ZdDim(sig);
        var sc = SideCode(side);
        Len(v, "v", 2, dim);
        var work = new double[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (sbyte* sp = sig)
        fixed (double* vp = v)
        fixed (double* wp = work)
        {
            code = Native.IsZeroDivisorFloatIn(Nz(sp), (nuint)sig.Length, sc, vp, (nuint)dim, wp, (nuint)work.Length - 1, &f, &det);
        }

        Check(code, in det);
        return f == 2 ? null : f == 1;
    }

    /// <summary>Gives a basis of the annihilator of an integer element.</summary>
    /// <param name="sig">The gamma values: at most 6, each -1, 0 or 1.</param>
    /// <param name="side">"left" or "right".</param>
    /// <param name="v">The coordinates.</param>
    /// <returns>The rows of the basis.</returns>
    public static long[][] AnnihilatorIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<long> v)
    {
        var dim = ZdDim(sig);
        var sc = SideCode(side);
        Len(v, "v", 2, dim);
        var work = new long[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var o = new long[(dim * dim) + 1];
        nuint count = 0;
        var det = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (long* vp = v)
        fixed (long* wp = work)
        fixed (long* op = o)
        {
            code = Native.AnnihilatorIn(Nz(sp), (nuint)sig.Length, sc, vp, (nuint)dim, wp, (nuint)work.Length - 1, op, (nuint)(dim * dim), &count, &det);
        }

        Check(code, in det);
        return Rows(o, dim, (int)count);
    }

    /// <summary>Gives a basis of the annihilator of a float element.</summary>
    /// <param name="sig">The gamma values: at most 6, each -1, 0 or 1.</param>
    /// <param name="side">"left" or "right".</param>
    /// <param name="v">The coordinates.</param>
    /// <returns>The rows of the basis.</returns>
    public static double[][] AnnihilatorFloatIn(ReadOnlySpan<sbyte> sig, string side, ReadOnlySpan<double> v)
    {
        var dim = ZdDim(sig);
        var sc = SideCode(side);
        Len(v, "v", 2, dim);
        var work = new double[(int)ZeroDivisorWorkLen((nuint)sig.Length) + 1];
        var o = new double[(dim * dim) + 1];
        nuint count = 0;
        var det = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (double* vp = v)
        fixed (double* wp = work)
        fixed (double* op = o)
        {
            code = Native.AnnihilatorFloatIn(Nz(sp), (nuint)sig.Length, sc, vp, (nuint)dim, wp, (nuint)work.Length - 1, op, (nuint)(dim * dim), &count, &det);
        }

        Check(code, in det);
        var rows = new double[(int)count][];
        for (var i = 0; i < rows.Length; i++)
        {
            rows[i] = o.AsSpan(i * dim, dim).ToArray();
        }

        return rows;
    }

    /// <summary>Counts the two-term zero divisors.</summary>
    /// <param name="levels">The number of doubling levels, at most 6.</param>
    /// <returns>The number of elements and the number of planes.</returns>
    public static (nuint Elements, nuint Planes) TwoTermZeroDivisorCount(nuint levels)
    {
        var det = default(Detail);
        nuint e = 0;
        nuint p = 0;
        var code = Native.TwoTermZeroDivisorCount(levels, &e, &p, &det);
        Check(code, in det);
        return (e, p);
    }

    /// <summary>Lists the planes of the two-term zero divisors.</summary>
    /// <param name="levels">The number of doubling levels, at most 6.</param>
    /// <returns>The planes, each a pair of basis indices.</returns>
    public static byte[][] TwoTermZeroDivisorPlanes(nuint levels)
    {
        var planes = (int)TwoTermZeroDivisorCount(levels).Planes;
        var o = new byte[(2 * planes) + 8];
        nuint total = 0;
        var det = default(Detail);
        int code;
        fixed (byte* op = o)
        {
            code = Native.TwoTermZeroDivisorPlanes(levels, op, (nuint)planes, &total, &det);
        }

        Check(code, in det);
        var r = new byte[planes][];
        for (var i = 0; i < planes; i++)
        {
            r[i] = [o[2 * i], o[(2 * i) + 1]];
        }

        return r;
    }

    /// <summary>Gives the 4 angles between the annihilators of two zero divisors.</summary>
    /// <param name="v">The first zero divisor.</param>
    /// <param name="u">The second zero divisor.</param>
    /// <returns>The 4 angles, in radians.</returns>
    public static double[] AnnihilatorAngles(ReadOnlySpan<double> v, ReadOnlySpan<double> u)
    {
        var o = new double[4];
        var det = default(Detail);
        int code;
        fixed (double* vp = v)
        fixed (double* up = u)
        fixed (double* op = o)
        {
            code = Native.AnnihilatorAngles(Nz(vp), (nuint)v.Length, Nz(up), (nuint)u.Length, op, 4, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Builds a zero divisor of dimension 16 from two imaginary octonions.</summary>
    /// <param name="a">The 7 imaginary coefficients of the first octonion.</param>
    /// <param name="b">The 7 imaginary coefficients of the second octonion.</param>
    /// <returns>The 16 coordinates.</returns>
    public static double[] ZeroDivisorFromOctonions(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var o = new double[16];
        var det = default(Detail);
        int code;
        fixed (double* ap = a)
        fixed (double* bp = b)
        fixed (double* op = o)
        {
            code = Native.ZeroDivisorFromOctonions(Nz(ap), (nuint)a.Length, Nz(bp), (nuint)b.Length, op, 16, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the matrix of the derivation of two octonions.</summary>
    /// <param name="a">The first octonion, 8 numbers.</param>
    /// <param name="b">The second octonion, 8 numbers.</param>
    /// <returns>The matrix of 64 numbers, row by row.</returns>
    public static double[] DerivationMatrix(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        Len(a, "a", 0, 8);
        Len(b, "b", 1, 8);
        var o = new double[64];
        var det = default(Detail);
        int code;
        fixed (double* ap = a)
        fixed (double* bp = b)
        fixed (double* op = o)
        {
            code = Native.DerivationMatrix(ap, bp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the exact matrix of the derivation of two integral octonions.</summary>
    /// <param name="a">The first octonion, 8 numbers.</param>
    /// <param name="b">The second octonion, 8 numbers.</param>
    /// <returns>The matrix of 64 numbers, row by row.</returns>
    public static long[] DerivationMatrixI64(ReadOnlySpan<long> a, ReadOnlySpan<long> b)
    {
        Len(a, "a", 0, 8);
        Len(b, "b", 1, 8);
        var o = new long[64];
        var det = default(Detail);
        int code;
        fixed (long* ap = a)
        fixed (long* bp = b)
        fixed (long* op = o)
        {
            code = Native.DerivationMatrixI64(ap, bp, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Tests whether a matrix is a derivation of the octonions.</summary>
    /// <param name="m">The matrix of 64 numbers, row by row.</param>
    /// <returns>True when it is.</returns>
    public static bool IsDerivation(ReadOnlySpan<double> m)
    {
        Len(m, "m", 0, 64);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (double* mp = m)
        {
            code = Native.IsDerivation(mp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Tests whether a matrix is an automorphism of the octonions.</summary>
    /// <param name="m">The matrix of 64 numbers, row by row.</param>
    /// <returns>True when it is.</returns>
    public static bool IsAutomorphism(ReadOnlySpan<double> m)
    {
        Len(m, "m", 0, 64);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (double* mp = m)
        {
            code = Native.IsAutomorphism(mp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Tests whether an exact matrix is a derivation of the octonions.</summary>
    /// <param name="m">The matrix of 64 numbers, row by row.</param>
    /// <returns>True when it is.</returns>
    public static bool IsDerivationI64(ReadOnlySpan<long> m)
    {
        Len(m, "m", 0, 64);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (long* mp = m)
        {
            code = Native.IsDerivationI64(mp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Tests whether an exact matrix is an automorphism of the octonions.</summary>
    /// <param name="m">The matrix of 64 numbers, row by row.</param>
    /// <returns>True when it is.</returns>
    public static bool IsAutomorphismI64(ReadOnlySpan<long> m)
    {
        Len(m, "m", 0, 64);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (long* mp = m)
        {
            code = Native.IsAutomorphismI64(mp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Gives the 14 matrices of the basis of the derivations.</summary>
    /// <returns>The 14 matrices, each of 64 numbers.</returns>
    public static double[][] DerivationBasis()
    {
        var o = new double[896];
        var det = default(Detail);
        int code;
        fixed (double* op = o)
        {
            code = Native.DerivationBasis(op, &det);
        }

        Check(code, in det);
        var r = new double[14][];
        for (var i = 0; i < 14; i++)
        {
            r[i] = o.AsSpan(i * 64, 64).ToArray();
        }

        return r;
    }

    /// <summary>Gives the 14 exact matrices of the basis of the derivations.</summary>
    /// <returns>The 14 matrices, each of 64 numbers.</returns>
    public static long[][] DerivationBasisI64()
    {
        var o = new long[896];
        var det = default(Detail);
        int code;
        fixed (long* op = o)
        {
            code = Native.DerivationBasisI64(op, &det);
        }

        Check(code, in det);
        return Rows(o, 64, 14);
    }

    /// <summary>Gives the automorphism of a triple of unit octonions.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <returns>The matrix of 64 numbers.</returns>
    public static double[] AutomorphismFromTriple(ReadOnlySpan<double> u)
    {
        Len(u, "u", 0, 24);
        var o = new double[64];
        var det = default(Detail);
        int code;
        fixed (double* up = u)
        fixed (double* op = o)
        {
            code = Native.AutomorphismFromTriple(up, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the exact automorphism of a triple of integral octonions.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <returns>The matrix of 64 numbers.</returns>
    public static long[] AutomorphismFromTripleI64(ReadOnlySpan<long> u)
    {
        Len(u, "u", 0, 24);
        var o = new long[64];
        var det = default(Detail);
        int code;
        fixed (long* up = u)
        fixed (long* op = o)
        {
            code = Native.AutomorphismFromTripleI64(up, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the 3 matrices of the triality of a triple.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <returns>The 3 matrices, each of 64 numbers.</returns>
    public static double[][] TrialityMatrices(ReadOnlySpan<double> u)
    {
        Len(u, "u", 0, 24);
        var o = new double[192];
        var det = default(Detail);
        int code;
        fixed (double* up = u)
        fixed (double* op = o)
        {
            code = Native.TrialityMatrices(up, op, &det);
        }

        Check(code, in det);
        var r = new double[3][];
        for (var i = 0; i < 3; i++)
        {
            r[i] = o.AsSpan(i * 64, 64).ToArray();
        }

        return r;
    }

    /// <summary>Gives the 3 exact matrices of the triality of a triple.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <returns>The 3 matrices, each of 64 numbers.</returns>
    public static long[][] TrialityMatricesI64(ReadOnlySpan<long> u)
    {
        Len(u, "u", 0, 24);
        var o = new long[192];
        var det = default(Detail);
        int code;
        fixed (long* up = u)
        fixed (long* op = o)
        {
            code = Native.TrialityMatricesI64(up, op, &det);
        }

        Check(code, in det);
        return Rows(o, 64, 3);
    }

    /// <summary>Tests the triality identity for a triple and two octonions.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <param name="x">The first octonion, 8 numbers.</param>
    /// <param name="y">The second octonion, 8 numbers.</param>
    /// <returns>True when the identity holds.</returns>
    public static bool TrialityIdentityHolds(ReadOnlySpan<double> u, ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        Len(u, "u", 0, 24);
        Len(x, "x", 1, 8);
        Len(y, "y", 2, 8);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (double* up = u)
        fixed (double* xp = x)
        fixed (double* yp = y)
        {
            code = Native.TrialityIdentityHolds(up, xp, yp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Tests the triality identity, exact, for a triple and two octonions.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <param name="x">The first octonion, 8 numbers.</param>
    /// <param name="y">The second octonion, 8 numbers.</param>
    /// <returns>True when the identity holds.</returns>
    public static bool TrialityIdentityHoldsI64(ReadOnlySpan<long> u, ReadOnlySpan<long> x, ReadOnlySpan<long> y)
    {
        Len(u, "u", 0, 24);
        Len(x, "x", 1, 8);
        Len(y, "y", 2, 8);
        var det = default(Detail);
        var f = 0;
        int code;
        fixed (long* up = u)
        fixed (long* xp = x)
        fixed (long* yp = y)
        {
            code = Native.TrialityIdentityHoldsI64(up, xp, yp, &f, &det);
        }

        return Flag(code, in det, f);
    }

    /// <summary>Gives how far a matrix is from a derivation.</summary>
    /// <param name="m">The matrix of 64 numbers, row by row.</param>
    /// <returns>The defect.</returns>
    public static double DerivationDefect(ReadOnlySpan<double> m)
    {
        Len(m, "m", 0, 64);
        var det = default(Detail);
        double o = 0;
        int code;
        fixed (double* mp = m)
        {
            code = Native.DerivationDefect(mp, &o, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives how far a matrix is from an automorphism.</summary>
    /// <param name="m">The matrix of 64 numbers, row by row.</param>
    /// <returns>The defect.</returns>
    public static double AutomorphismDefect(ReadOnlySpan<double> m)
    {
        Len(m, "m", 0, 64);
        var det = default(Detail);
        double o = 0;
        int code;
        fixed (double* mp = m)
        {
            code = Native.AutomorphismDefect(mp, &o, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the automorphism of a triple of float octonions, with a tolerance.</summary>
    /// <param name="u">The 24 numbers of the triple.</param>
    /// <param name="tol">The tolerance for the unit norm of each octonion.</param>
    /// <returns>The matrix of 64 numbers.</returns>
    public static double[] AutomorphismFromTripleFloat(ReadOnlySpan<double> u, double tol)
    {
        Len(u, "u", 0, 24);
        var o = new double[64];
        var det = default(Detail);
        int code;
        fixed (double* up = u)
        fixed (double* op = o)
        {
            code = Native.AutomorphismFromTripleFloat(up, tol, op, &det);
        }

        Check(code, in det);
        return o;
    }

    /// <summary>Gives the exponential of a derivation matrix and its defect.</summary>
    /// <param name="d">The matrix of 64 numbers, row by row.</param>
    /// <returns>The matrix of the exponential and its defect.</returns>
    public static ExpDerivationResult ExpDerivation(ReadOnlySpan<double> d)
    {
        Len(d, "d", 0, 64);
        var o = new double[64];
        double defect = 0;
        var det = default(Detail);
        int code;
        fixed (double* dp = d)
        fixed (double* op = o)
        {
            code = Native.ExpDerivation(dp, op, &defect, &det);
        }

        Check(code, in det);
        return new ExpDerivationResult(o, defect);
    }
}
