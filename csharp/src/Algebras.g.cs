// Generated from capi/include/ricemath_algebras.h. Do not edit by hand.
namespace RiceMath.Algebras;

public static unsafe partial class Algebras
{
    /// <summary>Calls <c>rm_algebras_cd_mul</c>.</summary>
    public static double[] Mul(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* bP = b)
            fixed (double* op = output)
            {
                code = Native.Mul(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_cd_conj</c>.</summary>
    public static double[] Conj(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Conj(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_inverse</c>.</summary>
    public static double[] Inverse(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Inverse(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_div_right</c>.</summary>
    public static double[] DivRight(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* bP = b)
            fixed (double* op = output)
            {
                code = Native.DivRight(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_div_left</c>.</summary>
    public static double[] DivLeft(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* bP = b)
            fixed (double* op = output)
            {
                code = Native.DivLeft(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_commutator</c>.</summary>
    public static double[] Commutator(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* bP = b)
            fixed (double* op = output)
            {
                code = Native.Commutator(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_associator</c>.</summary>
    public static double[] Associator(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<double> c)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* bP = b)
            fixed (double* cP = c)
            fixed (double* op = output)
            {
                code = Native.Associator(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, Nz(cP), (nuint)c.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_moufang_left</c>.</summary>
    public static double[] MoufangLeft(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* xP = x)
            fixed (double* yP = y)
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.MoufangLeft(Nz(sigP), (nuint)sig.Length, Nz(xP), (nuint)x.Length, Nz(yP), (nuint)y.Length, Nz(zP), (nuint)z.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_moufang_right</c>.</summary>
    public static double[] MoufangRight(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* xP = x)
            fixed (double* yP = y)
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.MoufangRight(Nz(sigP), (nuint)sig.Length, Nz(xP), (nuint)x.Length, Nz(yP), (nuint)y.Length, Nz(zP), (nuint)z.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_division_moufang_middle</c>.</summary>
    public static double[] MoufangMiddle(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* xP = x)
            fixed (double* yP = y)
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.MoufangMiddle(Nz(sigP), (nuint)sig.Length, Nz(xP), (nuint)x.Length, Nz(yP), (nuint)y.Length, Nz(zP), (nuint)z.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_cd_norm</c>.</summary>
    public static double Norm(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        double res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            {
                code = Native.Norm(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res;
    }

    /// <summary>Calls <c>rm_algebras_dual_sin</c>.</summary>
    public static double[] DualSin(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualSin(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_cos</c>.</summary>
    public static double[] DualCos(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualCos(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_tan</c>.</summary>
    public static double[] DualTan(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualTan(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_sinh</c>.</summary>
    public static double[] DualSinh(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualSinh(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_cosh</c>.</summary>
    public static double[] DualCosh(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualCosh(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_tanh</c>.</summary>
    public static double[] DualTanh(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualTanh(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_atan</c>.</summary>
    public static double[] DualAtan(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualAtan(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_sqrt</c>.</summary>
    public static double[] DualSqrt(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualSqrt(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_powf</c>.</summary>
    public static double[] DualPowf(ReadOnlySpan<double> x, double p)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualPowf(Nz(xP), (nuint)x.Length, p, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_asin</c>.</summary>
    public static double[] DualAsin(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualAsin(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_acos</c>.</summary>
    public static double[] DualAcos(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualAcos(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_asinh</c>.</summary>
    public static double[] DualAsinh(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualAsinh(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_acosh</c>.</summary>
    public static double[] DualAcosh(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualAcosh(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_atanh</c>.</summary>
    public static double[] DualAtanh(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualAtanh(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_exp_m1</c>.</summary>
    public static double[] DualExpM1(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualExpM1(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_dual_ln_1p</c>.</summary>
    public static double[] DualLn1p(ReadOnlySpan<double> x)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* xP = x)
            fixed (double* op = output)
            {
                code = Native.DualLn1p(Nz(xP), (nuint)x.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_exp</c>.</summary>
    public static double[] Exp(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Exp(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_ln</c>.</summary>
    public static double[] Ln(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Ln(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_powf</c>.</summary>
    public static double[] Powf(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, double p)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Powf(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, p, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_sin</c>.</summary>
    public static double[] Sin(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Sin(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_cos</c>.</summary>
    public static double[] Cos(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Cos(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_sinh</c>.</summary>
    public static double[] Sinh(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Sinh(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_cosh</c>.</summary>
    public static double[] Cosh(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.Cosh(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_left_mul_matrix</c>.</summary>
    public static double[] LeftMulMatrix(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig) * Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.LeftMulMatrix(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_right_mul_matrix</c>.</summary>
    public static double[] RightMulMatrix(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a)
    {
        var output = new double[Dim(sig) * Dim(sig)];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* op = output)
            {
                code = Native.RightMulMatrix(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, op, (nuint)output.Length, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_cross7</c>.</summary>
    public static double[] Cross7(ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        CheckLength("u", 0, u.Length, 7);
        CheckLength("v", 1, v.Length, 7);
        var output = new double[7];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* uP = u)
            fixed (double* vP = v)
            fixed (double* op = output)
            {
                code = Native.Cross7(Nz(uP), Nz(vP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_is_zero_divisor_pair</c>.</summary>
    public static bool IsZeroDivisorPair(ReadOnlySpan<sbyte> sig, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        int res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            fixed (double* aP = a)
            fixed (double* bP = b)
            {
                code = Native.IsZeroDivisorPair(Nz(sigP), (nuint)sig.Length, Nz(aP), (nuint)a.Length, Nz(bP), (nuint)b.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res != 0;
    }

    /// <summary>Calls <c>rm_algebras_is_commutative</c>.</summary>
    public static bool IsCommutative(ReadOnlySpan<sbyte> sig)
    {
        int res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            {
                code = Native.IsCommutative(Nz(sigP), (nuint)sig.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res != 0;
    }

    /// <summary>Calls <c>rm_algebras_is_associative</c>.</summary>
    public static bool IsAssociative(ReadOnlySpan<sbyte> sig)
    {
        int res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            {
                code = Native.IsAssociative(Nz(sigP), (nuint)sig.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res != 0;
    }

    /// <summary>Calls <c>rm_algebras_is_alternative</c>.</summary>
    public static bool IsAlternative(ReadOnlySpan<sbyte> sig)
    {
        int res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            {
                code = Native.IsAlternative(Nz(sigP), (nuint)sig.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res != 0;
    }

    /// <summary>Calls <c>rm_algebras_is_flexible</c>.</summary>
    public static bool IsFlexible(ReadOnlySpan<sbyte> sig)
    {
        int res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            {
                code = Native.IsFlexible(Nz(sigP), (nuint)sig.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res != 0;
    }

    /// <summary>Calls <c>rm_algebras_is_composition</c>.</summary>
    public static bool IsComposition(ReadOnlySpan<sbyte> sig)
    {
        int res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (sbyte* sigP = sig)
            {
                code = Native.IsComposition(Nz(sigP), (nuint)sig.Length, &res, &d);
            }
        }

        Check(code, in d);
        return res != 0;
    }

    /// <summary>Calls <c>rm_algebras_split_polar</c>.</summary>
    public static double[] SplitPolar(ReadOnlySpan<double> z)
    {
        CheckLength("z", 0, z.Length, 2);
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.SplitPolar(Nz(zP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_to_null_basis</c>.</summary>
    public static double[] ToNullBasis(ReadOnlySpan<double> z)
    {
        CheckLength("z", 0, z.Length, 2);
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.ToNullBasis(Nz(zP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_from_null_basis</c>.</summary>
    public static double[] FromNullBasis(ReadOnlySpan<double> p)
    {
        CheckLength("p", 0, p.Length, 2);
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* pP = p)
            fixed (double* op = output)
            {
                code = Native.FromNullBasis(Nz(pP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_sqrt</c>.</summary>
    public static double[] SplitSqrt(ReadOnlySpan<double> z)
    {
        CheckLength("z", 0, z.Length, 2);
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.SplitSqrt(Nz(zP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_sin</c>.</summary>
    public static double[] SplitSin(ReadOnlySpan<double> z)
    {
        CheckLength("z", 0, z.Length, 2);
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.SplitSin(Nz(zP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_cos</c>.</summary>
    public static double[] SplitCos(ReadOnlySpan<double> z)
    {
        CheckLength("z", 0, z.Length, 2);
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* zP = z)
            fixed (double* op = output)
            {
                code = Native.SplitCos(Nz(zP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_quaternion_to_matrix</c>.</summary>
    public static double[] SplitQuaternionToMatrix(ReadOnlySpan<double> q)
    {
        CheckLength("q", 0, q.Length, 4);
        var output = new double[4];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* qP = q)
            fixed (double* op = output)
            {
                code = Native.SplitQuaternionToMatrix(Nz(qP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_quaternion_from_matrix</c>.</summary>
    public static double[] SplitQuaternionFromMatrix(ReadOnlySpan<double> m)
    {
        CheckLength("m", 0, m.Length, 4);
        var output = new double[4];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* mP = m)
            fixed (double* op = output)
            {
                code = Native.SplitQuaternionFromMatrix(Nz(mP), op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_from_polar</c>.</summary>
    public static double[] SplitFromPolar(double rho, double phi)
    {
        var output = new double[2];
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* op = output)
            {
                code = Native.SplitFromPolar(rho, phi, op, &d);
            }
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Calls <c>rm_algebras_split_quaternion_kind</c>.</summary>
    public static int SplitQuaternionKind(ReadOnlySpan<double> q)
    {
        CheckLength("q", 0, q.Length, 4);
        sbyte res = 0;
        var d = default(Detail);
        int code;
        unsafe
        {
            fixed (double* qP = q)
            {
                code = Native.SplitQuaternionKind(Nz(qP), &res, &d);
            }
        }

        Check(code, in d);
        return res;
    }
}
