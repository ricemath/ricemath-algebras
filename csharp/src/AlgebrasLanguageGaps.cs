using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_algebras_associator_interval")]
    internal static unsafe partial int AssociatorInterval(sbyte* sig, nuint sig_len, Interval* a, nuint a_len, Interval* b, nuint b_len, Interval* c, nuint c_len, Interval* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_balanced_bracketing")]
    internal static unsafe partial int BalancedBracketing(nuint n, int* output, nuint out_len, nuint* written, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_big_ratio_normalize", StringMarshalling = StringMarshalling.Utf8)]
    internal static unsafe partial int BigRatioNormalize(string x, byte* output, nuint out_cap, nuint* needed, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_bracketing_count")]
    internal static unsafe partial int BracketingCount(nuint n, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_bracketing_length")]
    internal static unsafe partial int BracketingLength(nuint n, nuint* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_check_expression")]
    internal static unsafe partial int CheckExpression(int* steps, nuint steps_len, nuint input_count, nuint* stackSize, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_conj_interval")]
    internal static unsafe partial int ConjInterval(sbyte* sig, nuint sig_len, Interval* a, nuint a_len, Interval* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_evaluate_interval")]
    internal static unsafe partial int EvaluateInterval(sbyte* sig, nuint sig_len, int* steps, nuint steps_len, Interval* inputs, nuint inputs_len, nuint input_count, Interval* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_from_euler")]
    internal static unsafe partial int FromEuler(double* angles, int order, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_from_rotation_vector")]
    internal static unsafe partial int FromRotationVector(double* vector, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_interval_inverse")]
    internal static unsafe partial int IntervalInverse(sbyte* sig, nuint sig_len, Interval* a, nuint a_len, Interval* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_left_bracketing")]
    internal static unsafe partial int LeftBracketing(nuint n, int* output, nuint out_len, nuint* written, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_mean_rotation")]
    internal static unsafe partial int MeanRotation(double* quaternions, double* weights, nuint n, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_next_bracketing")]
    internal static unsafe partial int NextBracketing(int* word, nuint word_len, int* more, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_product_all_orders_interval")]
    internal static unsafe partial int ProductAllOrdersInterval(sbyte* sig, nuint sig_len, Interval* factors, nuint factors_len, nuint factor_count, Interval* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_quaternion_mul")]
    internal static unsafe partial int QuaternionMul(double* a, nuint a_len, double* b, nuint b_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_ratio_new")]
    internal static unsafe partial int RatioNew(Int128* x, Int128* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_right_bracketing")]
    internal static unsafe partial int RightBracketing(nuint n, int* output, nuint out_len, nuint* written, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_rotation_from_matrix")]
    internal static unsafe partial int RotationFromMatrix(double* matrix, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_to_axis_angle")]
    internal static unsafe partial int ToAxisAngle(double* q, double* axis, double* angle, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_to_euler")]
    internal static unsafe partial int ToEuler(double* q, int order, double* angles, int* gimbal, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_to_rotation_vector")]
    internal static unsafe partial int ToRotationVector(double* q, double* output, Detail* detail);

}

/// <summary>Bracketed expressions, interval bounds and rotation conversions.</summary>
public static unsafe partial class Algebras
{
    /// <summary>Reduces a fraction to lowest terms.</summary>
    /// <param name="num">The numerator.</param>
    /// <param name="den">The nonzero denominator.</param>
    /// <returns>The normalized fraction.</returns>
    public static Ratio RatioNew(Int128 num, Int128 den)
    {
        var block = (Int128*)NativeMemory.AlignedAlloc(64, 16);
        try
        {
            block[0] = num;
            block[1] = den;
            var d = default(Detail);
            Check(Native.RatioNew(block, block + 2, &d), in d);
            return new Ratio(block[2], block[3]);
        }
        finally
        {
            NativeMemory.AlignedFree(block);
        }
    }

    /// <summary>Reduces a decimal fraction of arbitrary size.</summary>
    /// <param name="x">Decimal text p/q or p, with positive denominator; no embedded zero byte.</param>
    /// <returns>The reduced fraction p/q.</returns>
    public static string BigRatioNormalize(string x)
    {
        ArgumentNullException.ThrowIfNull(x);
        if (x.Contains('\0'))
        {
            throw new AlgebrasException(ErrorKind.InvalidInput, 0, "x", "embedded zero byte");
        }
        var d = default(Detail);
        nuint needed;
        Check(Native.BigRatioNormalize(x, null, 0, &needed, &d), in d);
        var bytes = new byte[checked((int)needed)];
        fixed (byte* p = bytes)
        {
            Check(Native.BigRatioNormalize(x, p, needed, &needed, &d), in d);
        }
        return System.Text.Encoding.UTF8.GetString(bytes, 0, bytes.Length - 1);
    }

    /// <summary>Gives the step count of a bracketing.</summary>
    /// <param name="n">The positive number of factors.</param>
    /// <returns>The count; overflow throws AlgebrasException.</returns>
    public static nuint BracketingLength(nuint n)
    {
        nuint output;
        var d = default(Detail);
        Check(Native.BracketingLength(n, &output, &d), in d);
        return output;
    }

    /// <summary>Gives the number of bracketings.</summary>
    /// <param name="n">The positive number of factors.</param>
    /// <returns>The count; overflow throws AlgebrasException.</returns>
    public static ulong BracketingCount(nuint n)
    {
        ulong output;
        var d = default(Detail);
        Check(Native.BracketingCount(n, &output, &d), in d);
        return output;
    }

    /// <summary>Gives the left postfix product.</summary>
    /// <param name="n">The positive number of factors.</param>
    /// <returns>Postfix steps: input indices and -1 for multiplication.</returns>
    public static int[] LeftBracketing(nuint n)
    {
        var output = new int[checked((int)BracketingLength(n))];
        nuint written;
        var d = default(Detail);
        int code;
        fixed (int* p = output)
        {
            code = Native.LeftBracketing(n, p, (nuint)output.Length, &written, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the right postfix product.</summary>
    /// <param name="n">The positive number of factors.</param>
    /// <returns>Postfix steps: input indices and -1 for multiplication.</returns>
    public static int[] RightBracketing(nuint n)
    {
        var output = new int[checked((int)BracketingLength(n))];
        nuint written;
        var d = default(Detail);
        int code;
        fixed (int* p = output)
        {
            code = Native.RightBracketing(n, p, (nuint)output.Length, &written, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Gives the balanced postfix product.</summary>
    /// <param name="n">The positive number of factors.</param>
    /// <returns>Postfix steps: input indices and -1 for multiplication.</returns>
    public static int[] BalancedBracketing(nuint n)
    {
        var output = new int[checked((int)BracketingLength(n))];
        nuint written;
        var d = default(Detail);
        int code;
        fixed (int* p = output)
        {
            code = Native.BalancedBracketing(n, p, (nuint)output.Length, &written, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Checks a postfix expression.</summary>
    /// <param name="steps">Input indices, -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.</param>
    /// <param name="inputCount">The number of input elements.</param>
    /// <returns>The required stack size in elements.</returns>
    public static nuint CheckExpression(ReadOnlySpan<int> steps, nuint inputCount)
    {
        nuint output;
        var d = default(Detail);
        int code;
        fixed (int* p = steps)
        {
            code = Native.CheckExpression(Nz(p), (nuint)steps.Length, inputCount, &output, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Advances a bracketing in place.</summary>
    /// <param name="word">The current postfix product; unchanged after the last bracketing.</param>
    /// <returns>True if another bracketing was written.</returns>
    public static bool NextBracketing(Span<int> word)
    {
        int more;
        var d = default(Detail);
        int code;
        fixed (int* p = word)
        {
            code = Native.NextBracketing(Nz(p), (nuint)word.Length, &more, &d);
        }

        Check(code, in d);
        return more != 0;
    }

    /// <summary>Bounds the inverse; a norm containing zero is rejected.</summary>
    /// <param name="sig">The gamma values: at most six values from -1, 0 and 1.</param>
    /// <param name="a">The intervals, elements flattened in input order.</param>
    /// <returns>One interval per algebra component.</returns>
    public static Interval[] IntervalInverse(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a)
    {
        var output = new Interval[Dim(sig)];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (Interval* ap = a)
        fixed (Interval* op = output)
        {
            code = Native.IntervalInverse(Nz(sp), (nuint)sig.Length, Nz(ap), (nuint)a.Length, op, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Bounds the conjugate.</summary>
    /// <param name="sig">The gamma values: at most six values from -1, 0 and 1.</param>
    /// <param name="a">The intervals, elements flattened in input order.</param>
    /// <returns>One interval per algebra component.</returns>
    public static Interval[] ConjInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a)
    {
        var output = new Interval[Dim(sig)];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (Interval* ap = a)
        fixed (Interval* op = output)
        {
            code = Native.ConjInterval(Nz(sp), (nuint)sig.Length, Nz(ap), (nuint)a.Length, op, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Bounds (a b) c - a (b c).</summary>
    /// <param name="sig">The gamma values: at most six values from -1, 0 and 1.</param>
    /// <param name="a">The intervals, elements flattened in input order.</param>
    /// <param name="b">The intervals, elements flattened in input order.</param>
    /// <param name="c">The intervals, elements flattened in input order.</param>
    /// <returns>One interval per algebra component.</returns>
    public static Interval[] AssociatorInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> a, ReadOnlySpan<Interval> b, ReadOnlySpan<Interval> c)
    {
        var output = new Interval[Dim(sig)];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (Interval* ap = a)
        fixed (Interval* bp = b)
        fixed (Interval* cp = c)
        fixed (Interval* op = output)
        {
            code = Native.AssociatorInterval(Nz(sp), (nuint)sig.Length, Nz(ap), (nuint)a.Length, Nz(bp), (nuint)b.Length, Nz(cp), (nuint)c.Length, op, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Evaluates a postfix interval expression.</summary>
    /// <param name="sig">The gamma values: at most six values from -1, 0 and 1.</param>
    /// <param name="steps">The postfix expression.</param>
    /// <param name="inputs">The intervals, elements flattened in input order.</param>
    /// <param name="inputCount">The number of elements in the flat array.</param>
    /// <returns>One interval per algebra component.</returns>
    public static Interval[] EvaluateInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<int> steps, ReadOnlySpan<Interval> inputs, nuint inputCount)
    {
        var output = new Interval[Dim(sig)];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (int* wp = steps)
        fixed (Interval* inputsp = inputs)
        fixed (Interval* op = output)
        {
            code = Native.EvaluateInterval(Nz(sp), (nuint)sig.Length, Nz(wp), (nuint)steps.Length, Nz(inputsp), (nuint)inputs.Length, inputCount, op, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Bounds the product over every bracketing.</summary>
    /// <param name="sig">The gamma values: at most six values from -1, 0 and 1.</param>
    /// <param name="factors">The intervals, elements flattened in input order.</param>
    /// <param name="factorCount">The number of elements in the flat array.</param>
    /// <returns>One interval per algebra component.</returns>
    public static Interval[] ProductAllOrdersInterval(ReadOnlySpan<sbyte> sig, ReadOnlySpan<Interval> factors, nuint factorCount)
    {
        var output = new Interval[Dim(sig)];
        var d = default(Detail);
        int code;
        fixed (sbyte* sp = sig)
        fixed (Interval* factorsp = factors)
        fixed (Interval* op = output)
        {
            code = Native.ProductAllOrdersInterval(Nz(sp), (nuint)sig.Length, Nz(factorsp), (nuint)factors.Length, factorCount, op, (nuint)output.Length, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Multiplies two quaternions.</summary>
    /// <param name="a">The first quaternion: four numbers.</param>
    /// <param name="b">The second quaternion: four numbers.</param>
    /// <returns>The product (w, x, y, z).</returns>
    public static double[] QuaternionMul(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* ap = a)
        fixed (double* bp = b)
        fixed (double* op = output)
        {
            code = Native.QuaternionMul(Nz(ap), (nuint)a.Length, Nz(bp), (nuint)b.Length, op, 4, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Converts a proper rotation matrix to a quaternion.</summary>
    /// <param name="matrix">9 numbers; matrices are row major and quaternions are (w, x, y, z).</param>
    /// <returns>4 numbers.</returns>
    public static double[] RotationFromMatrix(ReadOnlySpan<double> matrix)
    {
        CheckLength("matrix", 0, matrix.Length, 9);
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* p = matrix)
        fixed (double* op = output)
        {
            code = Native.RotationFromMatrix(p, op, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Converts an angle vector in radians to a quaternion.</summary>
    /// <param name="vector">3 numbers; matrices are row major and quaternions are (w, x, y, z).</param>
    /// <returns>4 numbers.</returns>
    public static double[] FromRotationVector(ReadOnlySpan<double> vector)
    {
        CheckLength("vector", 0, vector.Length, 3);
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* p = vector)
        fixed (double* op = output)
        {
            code = Native.FromRotationVector(p, op, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Converts a quaternion to an angle vector in radians.</summary>
    /// <param name="q">4 numbers; matrices are row major and quaternions are (w, x, y, z).</param>
    /// <returns>3 numbers.</returns>
    public static double[] ToRotationVector(ReadOnlySpan<double> q)
    {
        CheckLength("q", 0, q.Length, 4);
        var output = new double[3];
        var d = default(Detail);
        int code;
        fixed (double* p = q)
        fixed (double* op = output)
        {
            code = Native.ToRotationVector(p, op, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Converts a quaternion to an axis and angle.</summary>
    /// <param name="q">Four numbers (w, x, y, z).</param>
    /// <returns>A unit axis and an angle in radians.</returns>
    public static (double[] Axis, double Angle) ToAxisAngle(ReadOnlySpan<double> q)
    {
        CheckLength("q", 0, q.Length, 4);
        var output = new double[3];
        double angle;
        var d = default(Detail);
        int code;
        fixed (double* p = q)
        fixed (double* op = output)
        {
            code = Native.ToAxisAngle(p, op, &angle, &d);
        }

        Check(code, in d);
        return (output, angle);
    }

    /// <summary>Converts Euler angles to a quaternion.</summary>
    /// <param name="angles">Angles in radians.</param>
    /// <param name="order">Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.</param>
    /// <returns>The quaternion (w, x, y, z).</returns>
    public static double[] FromEuler(ReadOnlySpan<double> angles, int order)
    {
        CheckLength("angles", 0, angles.Length, 3);
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* p = angles)
        fixed (double* op = output)
        {
            code = Native.FromEuler(p, order, op, &d);
        }

        Check(code, in d);
        return output;
    }

    /// <summary>Converts a quaternion to Euler angles.</summary>
    /// <param name="q">Quaternion (w, x, y, z).</param>
    /// <param name="order">Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.</param>
    /// <returns>The angles and gimbal lock flag.</returns>
    public static (double[] Angles, bool Gimbal) ToEuler(ReadOnlySpan<double> q, int order)
    {
        CheckLength("q", 0, q.Length, 4);
        var output = new double[3];
        int gimbal;
        var d = default(Detail);
        int code;
        fixed (double* p = q)
        fixed (double* op = output)
        {
            code = Native.ToEuler(p, order, op, &gimbal, &d);
        }

        Check(code, in d);
        return (output, gimbal != 0);
    }

    /// <summary>Gives the weighted mean rotation.</summary>
    /// <param name="quaternions">Flattened quaternions: four numbers (w, x, y, z) per weight.</param>
    /// <param name="weights">One nonnegative weight per quaternion; 1 to 64 entries with a positive sum.</param>
    /// <returns>The mean quaternion (w, x, y, z).</returns>
    public static double[] MeanRotation(ReadOnlySpan<double> quaternions, ReadOnlySpan<double> weights)
    {
        CheckLength("quaternions", 0, quaternions.Length, checked(weights.Length * 4));
        var output = new double[4];
        var d = default(Detail);
        int code;
        fixed (double* p = quaternions)
        fixed (double* w = weights)
        fixed (double* op = output)
        {
            code = Native.MeanRotation(Nz(p), Nz(w), (nuint)weights.Length, op, &d);
        }

        Check(code, in d);
        return output;
    }

}
