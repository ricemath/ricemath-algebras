// Generated from capi/include/ricemath_algebras.h. Do not edit by hand.
using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

internal static partial class Native
{
    internal const string Lib = "ricemath_algebras_capi";

    [LibraryImport(Lib, EntryPoint = "rm_algebras_version")]
    internal static partial nint Version();

    [LibraryImport(Lib, EntryPoint = "rm_algebras_basis_product")]
    internal static unsafe partial int BasisProduct(sbyte* gammas, nuint gammas_len, nuint i, nuint j, sbyte* out_sign, nuint* out_index, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_cd_mul")]
    internal static unsafe partial int Mul(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* b, nuint b_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_cd_conj")]
    internal static unsafe partial int Conj(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_inverse")]
    internal static unsafe partial int Inverse(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_div_right")]
    internal static unsafe partial int DivRight(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* b, nuint b_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_div_left")]
    internal static unsafe partial int DivLeft(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* b, nuint b_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_commutator")]
    internal static unsafe partial int Commutator(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* b, nuint b_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_associator")]
    internal static unsafe partial int Associator(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* b, nuint b_len, double* c, nuint c_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_moufang_left")]
    internal static unsafe partial int MoufangLeft(sbyte* sig, nuint sig_len, double* x, nuint x_len, double* y, nuint y_len, double* z, nuint z_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_moufang_right")]
    internal static unsafe partial int MoufangRight(sbyte* sig, nuint sig_len, double* x, nuint x_len, double* y, nuint y_len, double* z, nuint z_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_division_moufang_middle")]
    internal static unsafe partial int MoufangMiddle(sbyte* sig, nuint sig_len, double* x, nuint x_len, double* y, nuint y_len, double* z, nuint z_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_cd_norm")]
    internal static unsafe partial int Norm(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_sin")]
    internal static unsafe partial int DualSin(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_cos")]
    internal static unsafe partial int DualCos(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_tan")]
    internal static unsafe partial int DualTan(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_sinh")]
    internal static unsafe partial int DualSinh(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_cosh")]
    internal static unsafe partial int DualCosh(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_tanh")]
    internal static unsafe partial int DualTanh(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_atan")]
    internal static unsafe partial int DualAtan(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_sqrt")]
    internal static unsafe partial int DualSqrt(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_powf")]
    internal static unsafe partial int DualPowf(double* x, nuint x_len, double p, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_asin")]
    internal static unsafe partial int DualAsin(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_acos")]
    internal static unsafe partial int DualAcos(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_asinh")]
    internal static unsafe partial int DualAsinh(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_acosh")]
    internal static unsafe partial int DualAcosh(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_atanh")]
    internal static unsafe partial int DualAtanh(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_exp_m1")]
    internal static unsafe partial int DualExpM1(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_dual_ln_1p")]
    internal static unsafe partial int DualLn1p(double* x, nuint x_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_exp")]
    internal static unsafe partial int Exp(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_ln")]
    internal static unsafe partial int Ln(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_powf")]
    internal static unsafe partial int Powf(sbyte* sig, nuint sig_len, double* a, nuint a_len, double p, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_sin")]
    internal static unsafe partial int Sin(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_cos")]
    internal static unsafe partial int Cos(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_sinh")]
    internal static unsafe partial int Sinh(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_cosh")]
    internal static unsafe partial int Cosh(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_left_mul_matrix")]
    internal static unsafe partial int LeftMulMatrix(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_right_mul_matrix")]
    internal static unsafe partial int RightMulMatrix(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_cross7")]
    internal static unsafe partial int Cross7(double* u, double* v, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_two_term_zero_divisors")]
    internal static unsafe partial int TwoTermZeroDivisors(sbyte* sig, nuint sig_len, sbyte* output, nuint out_len, nuint* out_count, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_zero_divisor_pair")]
    internal static unsafe partial int IsZeroDivisorPair(sbyte* sig, nuint sig_len, double* a, nuint a_len, double* b, nuint b_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_commutative")]
    internal static unsafe partial int IsCommutative(sbyte* sig, nuint sig_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_associative")]
    internal static unsafe partial int IsAssociative(sbyte* sig, nuint sig_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_alternative")]
    internal static unsafe partial int IsAlternative(sbyte* sig, nuint sig_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_flexible")]
    internal static unsafe partial int IsFlexible(sbyte* sig, nuint sig_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_composition")]
    internal static unsafe partial int IsComposition(sbyte* sig, nuint sig_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_polar")]
    internal static unsafe partial int SplitPolar(double* z, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_to_null_basis")]
    internal static unsafe partial int ToNullBasis(double* z, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_from_null_basis")]
    internal static unsafe partial int FromNullBasis(double* p, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_sqrt")]
    internal static unsafe partial int SplitSqrt(double* z, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_sin")]
    internal static unsafe partial int SplitSin(double* z, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_cos")]
    internal static unsafe partial int SplitCos(double* z, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_quaternion_to_matrix")]
    internal static unsafe partial int SplitQuaternionToMatrix(double* q, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_quaternion_from_matrix")]
    internal static unsafe partial int SplitQuaternionFromMatrix(double* m, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_from_polar")]
    internal static unsafe partial int SplitFromPolar(double rho, double phi, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_split_quaternion_kind")]
    internal static unsafe partial int SplitQuaternionKind(double* q, sbyte* output, Detail* detail);
}
