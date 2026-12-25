// Generated from capi/include/ricemath_algebras_octonion.h by csharp/tools/gen_native_oct.py. Do not edit by hand.
using System.Runtime.InteropServices;

namespace RiceMath.Algebras;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_hurwitz")]
    internal static unsafe partial int IsHurwitz(long* x, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_integral_octonion")]
    internal static unsafe partial int IsIntegralOctonion(nuint order, long* x, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_mul")]
    internal static unsafe partial int HurwitzMul(long* a, long* b, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_norm")]
    internal static unsafe partial int HurwitzNorm(long* a, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_integral_octonion_mul")]
    internal static unsafe partial int IntegralOctonionMul(nuint order, long* a, long* b, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_norm")]
    internal static unsafe partial int OctonionNorm(nuint order, long* a, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_count")]
    internal static unsafe partial int HurwitzCount(ulong n, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_count")]
    internal static unsafe partial int OctonionCount(ulong n, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_for_each")]
    internal static unsafe partial int HurwitzForEach(ulong n, delegate* unmanaged<long*, void*, void> callback, void* ctx, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_for_each")]
    internal static unsafe partial int OctonionForEach(nuint order, ulong n, delegate* unmanaged<long*, void*, void> callback, void* ctx, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_unit")]
    internal static unsafe partial int HurwitzUnit(nuint index, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_unit")]
    internal static unsafe partial int OctonionUnit(nuint order, nuint index, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_nearest")]
    internal static unsafe partial int HurwitzNearest(double* p, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_nearest_exact")]
    internal static unsafe partial int HurwitzNearestExact(long* num, long* den, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_nearest")]
    internal static unsafe partial int OctonionNearest(nuint order, double* p, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_nearest_exact")]
    internal static unsafe partial int OctonionNearestExact(nuint order, long* num, long* den, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_div_rem_right")]
    internal static unsafe partial int HurwitzDivRemRight(long* a, long* b, long* quotient, long* remainder, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_hurwitz_div_rem_left")]
    internal static unsafe partial int HurwitzDivRemLeft(long* a, long* b, long* quotient, long* remainder, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_div_rem_right")]
    internal static unsafe partial int OctonionDivRemRight(nuint order, long* a, long* b, long* quotient, long* remainder, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_octonion_div_rem_left")]
    internal static unsafe partial int OctonionDivRemLeft(nuint order, long* a, long* b, long* quotient, long* remainder, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_zero_divisor_work_len")]
    internal static unsafe partial int ZeroDivisorWorkLen(nuint levels, nuint* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_zero_divisor_in")]
    internal static unsafe partial int IsZeroDivisorIn(sbyte* sig, nuint sig_len, int side_code, long* v, nuint v_len, long* work, nuint work_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_zero_divisor_float_in")]
    internal static unsafe partial int IsZeroDivisorFloatIn(sbyte* sig, nuint sig_len, int side_code, double* v, nuint v_len, double* work, nuint work_len, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_annihilator_in")]
    internal static unsafe partial int AnnihilatorIn(sbyte* sig, nuint sig_len, int side_code, long* v, nuint v_len, long* work, nuint work_len, long* output, nuint out_len, nuint* out_count, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_annihilator_float_in")]
    internal static unsafe partial int AnnihilatorFloatIn(sbyte* sig, nuint sig_len, int side_code, double* v, nuint v_len, double* work, nuint work_len, double* output, nuint out_len, nuint* out_count, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_two_term_zero_divisor_count")]
    internal static unsafe partial int TwoTermZeroDivisorCount(nuint levels, nuint* out_elements, nuint* out_planes, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_two_term_zero_divisor_planes")]
    internal static unsafe partial int TwoTermZeroDivisorPlanes(nuint levels, byte* output, nuint out_len, nuint* out_count, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_annihilator_angles")]
    internal static unsafe partial int AnnihilatorAngles(double* v, nuint v_len, double* u, nuint u_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_zero_divisor_from_octonions")]
    internal static unsafe partial int ZeroDivisorFromOctonions(double* a, nuint a_len, double* b, nuint b_len, double* output, nuint out_len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_derivation_matrix")]
    internal static unsafe partial int DerivationMatrix(double* a, double* b, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_derivation")]
    internal static unsafe partial int IsDerivation(double* m, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_automorphism")]
    internal static unsafe partial int IsAutomorphism(double* m, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_derivation_basis")]
    internal static unsafe partial int DerivationBasis(double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_automorphism_from_triple")]
    internal static unsafe partial int AutomorphismFromTriple(double* u, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_triality_matrices")]
    internal static unsafe partial int TrialityMatrices(double* u, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_triality_identity_holds")]
    internal static unsafe partial int TrialityIdentityHolds(double* u, double* x, double* y, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_derivation_matrix_i64")]
    internal static unsafe partial int DerivationMatrixI64(long* a, long* b, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_derivation_i64")]
    internal static unsafe partial int IsDerivationI64(long* m, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_is_automorphism_i64")]
    internal static unsafe partial int IsAutomorphismI64(long* m, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_derivation_basis_i64")]
    internal static unsafe partial int DerivationBasisI64(long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_automorphism_from_triple_i64")]
    internal static unsafe partial int AutomorphismFromTripleI64(long* u, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_triality_matrices_i64")]
    internal static unsafe partial int TrialityMatricesI64(long* u, long* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_triality_identity_holds_i64")]
    internal static unsafe partial int TrialityIdentityHoldsI64(long* u, long* x, long* y, int* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_derivation_defect")]
    internal static unsafe partial int DerivationDefect(double* m, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_automorphism_defect")]
    internal static unsafe partial int AutomorphismDefect(double* m, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_automorphism_from_triple_float")]
    internal static unsafe partial int AutomorphismFromTripleFloat(double* u, double tol, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_algebras_exp_derivation")]
    internal static unsafe partial int ExpDerivation(double* d, double* out_m, double* out_defect, Detail* detail);
}
