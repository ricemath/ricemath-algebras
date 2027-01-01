/* MEX gateway of the exact, bound, rotation and uncertainty functions of ricemath.algebras.
 * Call: ricemath_algebras_exact_mex('functions') or (name, arg1, ...).
 * Fractions travel as doubles that hold whole numbers up to 2^53 (a 2 by n array: numerators in
 * row 1, denominators in row 2); longer fractions use the text functions. An interval list is a
 * 2 by n array (lo in row 1, hi in row 2). A covariance is an n by n matrix.
 * A function with one result may return the error as a second output; a function that returns a
 * value and a covariance (nouts 2) throws its errors. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include <mex.h>

#include "ricemath_algebras.h"
#include "ricemath_algebras_exact.h"
#include "ricemath_algebras_octonion.h"

#define RM_ID_PREFIX "ricemath:algebras:"
#define RM_MAX_SIG 6U
#define RM_WHOLE_LIMIT 9007199254740992.0
#define RM_ZERO_LEN 8192U

typedef int32_t (*RmHandler)(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail);

typedef struct RmExactEntry {
    const char *name;
    size_t nargs;
    int nouts;
    RmHandler call;
} RmExactEntry;

static void fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, RM_ID_PREFIX "%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static void fail_code(int32_t code, const RmAlgebrasErrorDetail *detail, int nlhs, mxArray *plhs[])
{
    char text[256];
    const char *kind = rm_algebras_error_kind_name(code);
    if (rm_algebras_error_kind(code) == RM_ALGEBRAS_INVALID_INPUT) {
        (void)snprintf(text, sizeof text, "invalid input %s: %s", detail->field, detail->reason);
    } else {
        (void)snprintf(text, sizeof text, "%s: %s",
                       rm_algebras_error_kind(code) == RM_ALGEBRAS_NO_VALUE ? "no value" : kind,
                       detail->reason);
    }
    if (nlhs < 2) {
        fail(kind, text);
        return;
    }
    const char *fields[] = {"status", "kind_name", "message", "field", "reason", "set"};
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[1] = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(plhs[1], 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(plhs[1], 0, "kind_name", mxCreateString(kind));
    mxSetField(plhs[1], 0, "message", mxCreateString(text));
    mxSetField(plhs[1], 0, "field", mxCreateString(detail->field));
    mxSetField(plhs[1], 0, "reason", mxCreateString(detail->reason));
    mxSetField(plhs[1], 0, "set", mxCreateDoubleScalar((double)detail->set));
}

/* A real full double array; the data pointer is never null. */
static const double *real_data(const mxArray *arr, size_t *len)
{
    static const double none[RM_ZERO_LEN] = {0.0};
    if (!mxIsDouble(arr) || mxIsComplex(arr) || mxIsSparse(arr)) {
        fail("invalid_input", "every numeric input must be a real full double array");
        return none;
    }
    *len = mxGetNumberOfElements(arr);
    return *len == 0U ? none : mxGetPr(arr);
}

static double real_scalar(const mxArray *arr)
{
    size_t len = 0U;
    const double *data = real_data(arr, &len);
    if (len != 1U) {
        fail("invalid_input", "a scalar input must be one number");
        return 0.0;
    }
    return data[0];
}

static size_t read_sig(const mxArray *arr, int8_t sig[RM_MAX_SIG])
{
    size_t len = 0U;
    const double *data = real_data(arr, &len);
    if (len > RM_MAX_SIG) {
        fail("invalid_input", "a signature has at most six gammas");
        return 0U;
    }
    for (size_t k = 0; k < len; ++k) {
        if (data[k] != -1.0 && data[k] != 0.0 && data[k] != 1.0) {
            fail("invalid_input", "a gamma must be -1, 0 or 1");
            return 0U;
        }
        sig[k] = (int8_t)data[k];
    }
    return len;
}

/* The values of a vector input: its length must be `want`. */
static const double *vector_of(const mxArray *arr, size_t want)
{
    size_t len = 0U;
    const double *data = real_data(arr, &len);
    if (len != want) {
        fail("invalid_input", "an input has the wrong number of elements");
    }
    return data;
}

/* A square matrix input as row-by-row values (the layout of the C library). */
static double *matrix_rows(const mxArray *arr, size_t n)
{
    const double *data = vector_of(arr, n * n);
    double *rows = mxCalloc(n * n, sizeof(double));
    for (size_t i = 0; i < n; ++i) {
        for (size_t j = 0; j < n; ++j) {
            rows[(i * n) + j] = data[(j * n) + i];
        }
    }
    return rows;
}

static mxArray *matrix_out(const double *rows, size_t n)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)n, (mwSize)n, mxREAL);
    double *out = mxGetPr(res);
    for (size_t i = 0; i < n; ++i) {
        for (size_t j = 0; j < n; ++j) {
            out[(j * n) + i] = rows[(i * n) + j];
        }
    }
    return res;
}

static mxArray *column_out(const double *values, size_t n)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    if (n > 0U) {
        (void)memcpy(mxGetPr(res), values, n * sizeof(double));
    }
    return res;
}

static rm_algebras_i128 whole(double value)
{
    if (!(fabs(value) <= RM_WHOLE_LIMIT) || value != floor(value)) {
        fail("invalid_input", "a fraction part must be a whole number below 2^53 (use the text functions)");
        return 0;
    }
    return (rm_algebras_i128)value;
}

static double narrow(rm_algebras_i128 value)
{
    if (value > (rm_algebras_i128)RM_WHOLE_LIMIT || value < -(rm_algebras_i128)RM_WHOLE_LIMIT) {
        fail("overflow", "a fraction part does not fit a double: use the text functions");
        return 0.0;
    }
    return (double)value;
}

/* A 2 by n array of fractions (row 1 numerators, row 2 denominators). */
static RmAlgebrasRatio *ratios_in(const mxArray *arr, size_t n)
{
    const double *data = vector_of(arr, 2U * n);
    RmAlgebrasRatio *res = mxCalloc(n == 0U ? 1U : n, sizeof(RmAlgebrasRatio));
    for (size_t k = 0; k < n; ++k) {
        res[k].num = whole(data[2U * k]);
        res[k].den = whole(data[(2U * k) + 1U]);
    }
    return res;
}

static mxArray *ratios_out(const RmAlgebrasRatio *values, size_t n)
{
    mxArray *res = mxCreateDoubleMatrix(2, (mwSize)n, mxREAL);
    double *out = mxGetPr(res);
    for (size_t k = 0; k < n; ++k) {
        out[2U * k] = narrow(values[k].num);
        out[(2U * k) + 1U] = narrow(values[k].den);
    }
    return res;
}

static mxArray *ratio_one(const RmAlgebrasRatio *value, int32_t code)
{
    mxArray *res = mxCreateDoubleMatrix(2, code == 0 ? 1 : 0, mxREAL);
    if (code == 0) {
        double *out = mxGetPr(res);
        out[0] = narrow(value->num);
        out[1] = narrow(value->den);
    }
    return res;
}

static int32_t h_ratio(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, int inverse)
{
    RmAlgebrasRatio x = {whole(real_scalar(args[0])), whole(real_scalar(args[1]))};
    RmAlgebrasRatio out = {0, 1};
    const int32_t code = inverse ? rm_algebras_ratio_inverse(&x, &out, detail)
                                 : rm_algebras_ratio_new(&x, &out, detail);
    res[0] = ratio_one(&out, code);
    return code;
}

static int32_t h_ratio_new(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return h_ratio(args, res, detail, 0);
}

static int32_t h_ratio_inverse(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return h_ratio(args, res, detail, 1);
}

static int32_t h_exact_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasRatio *a = ratios_in(args[1], dim);
    const RmAlgebrasRatio *b = ratios_in(args[2], dim);
    RmAlgebrasRatio *out = mxCalloc(dim, sizeof(RmAlgebrasRatio));
    const int32_t code = rm_algebras_exact_mul(sig, sig_len, a, dim, b, dim, out, dim, detail);
    res[0] = ratios_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_exact_conj(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasRatio *a = ratios_in(args[1], dim);
    RmAlgebrasRatio *out = mxCalloc(dim, sizeof(RmAlgebrasRatio));
    const int32_t code = rm_algebras_exact_conj(sig, sig_len, a, dim, out, dim, detail);
    res[0] = ratios_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_exact_norm(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasRatio *a = ratios_in(args[1], dim);
    RmAlgebrasRatio out = {0, 1};
    const int32_t code = rm_algebras_exact_norm(sig, sig_len, a, dim, &out, detail);
    res[0] = ratio_one(&out, code);
    return code;
}

/* A fraction list of any length (2 by n); the C library checks the length. */
static RmAlgebrasRatio *ratio_list(const mxArray *arr, size_t *n)
{
    size_t len = 0U;
    (void)real_data(arr, &len);
    if (len % 2U != 0U) {
        fail("invalid_input", "fractions are a 2 by n array");
        return mxCalloc(1U, sizeof(RmAlgebrasRatio));
    }
    *n = len / 2U;
    return ratios_in(arr, *n);
}

static int32_t h_associator_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasRatio *a = ratios_in(args[1], dim);
    const RmAlgebrasRatio *b = ratios_in(args[2], dim);
    const RmAlgebrasRatio *c = ratios_in(args[3], dim);
    RmAlgebrasRatio *out = mxCalloc(dim, sizeof(RmAlgebrasRatio));
    const int32_t code = rm_algebras_associator_exact(sig, sig_len, a, dim, b, dim, c, dim, out, dim, detail);
    res[0] = ratios_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_inverse_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasRatio *a = ratios_in(args[1], dim);
    RmAlgebrasRatio *out = mxCalloc(dim, sizeof(RmAlgebrasRatio));
    const int32_t code = rm_algebras_inverse_exact(sig, sig_len, a, dim, out, dim, detail);
    res[0] = ratios_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t quotient_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, int right)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasRatio *a = ratios_in(args[1], dim);
    const RmAlgebrasRatio *b = ratios_in(args[2], dim);
    RmAlgebrasRatio *out = mxCalloc(dim, sizeof(RmAlgebrasRatio));
    const int32_t code = right ? rm_algebras_div_right_exact(sig, sig_len, a, dim, b, dim, out, dim, detail)
                               : rm_algebras_div_left_exact(sig, sig_len, a, dim, b, dim, out, dim, detail);
    res[0] = ratios_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_div_right_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return quotient_exact(args, res, detail, 1);
}

static int32_t h_div_left_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return quotient_exact(args, res, detail, 0);
}

static int32_t h_zero_divisor_quartic(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t n = 0U;
    const RmAlgebrasRatio *v = ratio_list(args[0], &n);
    RmAlgebrasRatio out = {0, 1};
    const int32_t code = rm_algebras_zero_divisor_quartic(v, n, &out, detail);
    res[0] = ratio_one(&out, code);
    return code;
}

static int32_t h_left_determinant(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t n = 0U;
    const RmAlgebrasRatio *v = ratio_list(args[0], &n);
    RmAlgebrasRatio out = {0, 1};
    const int32_t code = rm_algebras_left_determinant(v, n, &out, detail);
    res[0] = ratio_one(&out, code);
    return code;
}

/* Big fractions: the text comes in and goes out as one char row. */
static int32_t big_text(const mxArray *const args[], size_t count, mxArray *res[],
                        RmAlgebrasErrorDetail *detail)
{
    char *text[2] = {NULL, NULL};
    for (size_t k = 0; k < count; ++k) {
        if (!mxIsChar(args[k])) {
            fail("invalid_input", "a big fraction must be text");
            return 0;
        }
        text[k] = mxArrayToString(args[k]);
    }
    size_t needed = 0U;
    int32_t code = count == 1U ? rm_algebras_big_ratio_normalize(text[0], NULL, 0U, &needed, detail)
                               : rm_algebras_big_ratio_quotient(text[0], text[1], NULL, 0U, &needed, detail);
    if (code != 0) {
        res[0] = mxCreateString("");
        return code;
    }
    char *buf = mxCalloc(needed + 1U, 1U);
    code = count == 1U ? rm_algebras_big_ratio_normalize(text[0], buf, needed, &needed, detail)
                       : rm_algebras_big_ratio_quotient(text[0], text[1], buf, needed, &needed, detail);
    res[0] = mxCreateString(code == 0 ? buf : "");
    return code;
}

static int32_t h_big_normalize(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return big_text(args, 1U, res, detail);
}

static int32_t h_big_quotient(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return big_text(args, 2U, res, detail);
}

static const RmAlgebrasInterval *intervals_in(const mxArray *arr, size_t n)
{
    const double *data = vector_of(arr, 2U * n);
    RmAlgebrasInterval *res = mxCalloc(n == 0U ? 1U : n, sizeof(RmAlgebrasInterval));
    for (size_t k = 0; k < n; ++k) {
        res[k].lo = data[2U * k];
        res[k].hi = data[(2U * k) + 1U];
    }
    return res;
}

static mxArray *intervals_out(const RmAlgebrasInterval *values, size_t n)
{
    mxArray *res = mxCreateDoubleMatrix(2, (mwSize)n, mxREAL);
    double *out = mxGetPr(res);
    for (size_t k = 0; k < n; ++k) {
        out[2U * k] = values[k].lo;
        out[(2U * k) + 1U] = values[k].hi;
    }
    return res;
}

static int32_t h_interval_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasInterval *a = intervals_in(args[1], dim);
    const RmAlgebrasInterval *b = intervals_in(args[2], dim);
    RmAlgebrasInterval *out = mxCalloc(dim, sizeof(RmAlgebrasInterval));
    const int32_t code = rm_algebras_interval_mul(sig, sig_len, a, dim, b, dim, out, dim, detail);
    res[0] = intervals_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_interval_inverse(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasInterval *a = intervals_in(args[1], dim);
    RmAlgebrasInterval *out = mxCalloc(dim, sizeof(RmAlgebrasInterval));
    const int32_t code = rm_algebras_interval_inverse(sig, sig_len, a, dim, out, dim, detail);
    res[0] = intervals_out(out, code == 0 ? dim : 0U);
    return code;
}

static mxArray *interval_one(const RmAlgebrasInterval *value, int32_t code)
{
    mxArray *res = mxCreateDoubleMatrix(2, code == 0 ? 1 : 0, mxREAL);
    if (code == 0) {
        double *out = mxGetPr(res);
        out[0] = value->lo;
        out[1] = value->hi;
    }
    return res;
}

static int32_t h_interval_norm(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasInterval *a = intervals_in(args[1], dim);
    RmAlgebrasInterval out = {0.0, 0.0};
    const int32_t code = rm_algebras_interval_norm(sig, sig_len, a, dim, &out, detail);
    res[0] = interval_one(&out, code);
    return code;
}

typedef int32_t (*RmFast)(const double *a, size_t a_len, const double *b, size_t b_len, double *out,
                          size_t out_len, RmAlgebrasErrorDetail *detail);

static int32_t fast_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail,
                        size_t dim, RmFast func)
{
    const double *a = vector_of(args[0], dim);
    const double *b = vector_of(args[1], dim);
    double *out = mxCalloc(dim, sizeof(double));
    const int32_t code = func(a, dim, b, dim, out, dim, detail);
    res[0] = column_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_quaternion_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return fast_mul(args, res, detail, 4U, rm_algebras_quaternion_mul);
}

static int32_t h_octonion_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return fast_mul(args, res, detail, 8U, rm_algebras_octonion_mul);
}

static int32_t h_split_octonion_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return fast_mul(args, res, detail, 8U, rm_algebras_split_octonion_mul);
}

static int32_t h_rotate(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[3] = {0.0, 0.0, 0.0};
    const int32_t code = rm_algebras_rotate(vector_of(args[0], 4U), vector_of(args[1], 3U), out, detail);
    res[0] = column_out(out, code == 0 ? 3U : 0U);
    return code;
}

static int32_t h_rotation_to_matrix(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[9] = {0.0};
    const int32_t code = rm_algebras_rotation_to_matrix(vector_of(args[0], 4U), out, detail);
    res[0] = code == 0 ? matrix_out(out, 3U) : column_out(out, 0U);
    return code;
}

static int32_t h_from_axis_angle(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code = rm_algebras_from_axis_angle(vector_of(args[0], 3U), real_scalar(args[1]), out, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static int32_t h_angle_between(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[1] = {0.0};
    const int32_t code = rm_algebras_angle_between(vector_of(args[0], 4U), vector_of(args[1], 4U), out, detail);
    res[0] = column_out(out, code == 0 ? 1U : 0U);
    return code;
}

static int32_t h_slerp(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code = rm_algebras_slerp(vector_of(args[0], 4U), vector_of(args[1], 4U),
                                           real_scalar(args[2]), out, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static int32_t h_rotate_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[3] = {0.0};
    double cov[9] = {0.0};
    const int32_t code = rm_algebras_rotate_u(vector_of(args[0], 4U), matrix_rows(args[1], 3U),
                                              vector_of(args[2], 3U), matrix_rows(args[3], 3U), out, cov, detail);
    res[0] = column_out(out, code == 0 ? 3U : 0U);
    res[1] = matrix_out(cov, 3U);
    return code;
}

static int32_t h_compose_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    double cov[9] = {0.0};
    const int32_t code = rm_algebras_compose_u(vector_of(args[0], 4U), matrix_rows(args[1], 3U),
                                               vector_of(args[2], 4U), matrix_rows(args[3], 3U), out, cov, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    res[1] = matrix_out(cov, 3U);
    return code;
}

static int32_t h_inverse_rotation_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    double cov[9] = {0.0};
    const int32_t code = rm_algebras_inverse_rotation_u(vector_of(args[0], 4U), matrix_rows(args[1], 3U),
                                                        out, cov, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    res[1] = matrix_out(cov, 3U);
    return code;
}

static int32_t h_mul_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    double *out = mxCalloc(dim, sizeof(double));
    double *cov = mxCalloc(dim * dim, sizeof(double));
    const int32_t code = rm_algebras_mul_u(sig, sig_len, vector_of(args[1], dim), matrix_rows(args[2], dim),
                                           vector_of(args[3], dim), matrix_rows(args[4], dim), out, cov, detail);
    res[0] = column_out(out, code == 0 ? dim : 0U);
    res[1] = matrix_out(cov, dim);
    return code;
}

static int32_t quotient_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, int right)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    double *out = mxCalloc(dim, sizeof(double));
    double *cov = mxCalloc(dim * dim, sizeof(double));
    const double *a = vector_of(args[1], dim);
    const double *ca = matrix_rows(args[2], dim);
    const double *b = vector_of(args[3], dim);
    const double *cb = matrix_rows(args[4], dim);
    const int32_t code = right ? rm_algebras_div_right_u(sig, sig_len, a, ca, b, cb, out, cov, detail)
                               : rm_algebras_div_left_u(sig, sig_len, a, ca, b, cb, out, cov, detail);
    res[0] = column_out(out, code == 0 ? dim : 0U);
    res[1] = matrix_out(cov, dim);
    return code;
}

static int32_t h_div_right_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return quotient_u(args, res, detail, 1);
}

static int32_t h_div_left_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return quotient_u(args, res, detail, 0);
}

/* evaluate_u(sig, steps, inputs, covs): inputs is dim by k, covs is dim by dim by k. */
static int32_t h_evaluate_u(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    size_t steps_len = 0U;
    const double *steps_in = real_data(args[1], &steps_len);
    int32_t *steps = mxCalloc(steps_len == 0U ? 1U : steps_len, sizeof(int32_t));
    for (size_t k = 0; k < steps_len; ++k) {
        if (steps_in[k] != floor(steps_in[k]) || fabs(steps_in[k]) > 1.0e9) {
            fail("invalid_input", "a step is a whole number");
            return 0;
        }
        steps[k] = (int32_t)steps_in[k];
    }
    size_t in_len = 0U;
    const double *inputs = real_data(args[2], &in_len);
    const size_t count = in_len / dim;
    if (in_len % dim != 0U) {
        fail("invalid_input", "inputs holds dim numbers for each input");
        return 0;
    }
    const double *cov_in = vector_of(args[3], count * dim * dim);
    double *covs = mxCalloc((count * dim * dim) + 1U, sizeof(double));
    for (size_t c = 0; c < count; ++c) {
        for (size_t i = 0; i < dim; ++i) {
            for (size_t j = 0; j < dim; ++j) {
                covs[(c * dim * dim) + (i * dim) + j] = cov_in[(c * dim * dim) + (j * dim) + i];
            }
        }
    }
    double *out = mxCalloc(dim, sizeof(double));
    double *cov = mxCalloc(dim * dim, sizeof(double));
    const int32_t code =
        rm_algebras_evaluate_u(sig, sig_len, steps, steps_len, inputs, covs, count, out, cov, detail);
    res[0] = column_out(out, code == 0 ? dim : 0U);
    res[1] = matrix_out(cov, dim);
    return code;
}

static int32_t h_octonion_table_product(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    const double table = real_scalar(args[0]);
    const double i = real_scalar(args[1]);
    const double j = real_scalar(args[2]);
    if (!(i >= 0.0 && i <= 1.0e9 && i == floor(i) && j >= 0.0 && j <= 1.0e9 && j == floor(j)) ||
        !(table == 0.0 || table == 1.0)) {
        fail("invalid_input", "the table is 0 or 1 and an index is a whole number");
        return 0;
    }
    int8_t sign = 0;
    size_t index = 0U;
    const int32_t code =
        rm_algebras_octonion_table_product((int32_t)table, (size_t)i, (size_t)j, &sign, &index, detail);
    res[0] = mxCreateDoubleMatrix(code == 0 ? 2 : 0, 1, mxREAL);
    if (code == 0) {
        double *out = mxGetPr(res[0]);
        out[0] = (double)sign;
        out[1] = (double)index;
    }
    return code;
}

/* Integral quaternions and octonions: an element is doubled whole numbers (1/2 is stored as 1). */
#define RM_FOR_EACH_LIMIT 1048576U

static int64_t whole_i64(double value)
{
    return (int64_t)whole(value);
}

/* A non-negative whole number input (an order, an index or a count). */
static uint64_t count_in(const mxArray *arr)
{
    const double value = real_scalar(arr);
    if (value < 0.0) {
        fail("invalid_input", "a count, order or index must not be negative");
        return 0U;
    }
    return (uint64_t)whole_i64(value);
}

static int64_t *ints_in(const mxArray *arr, size_t n)
{
    const double *data = vector_of(arr, n);
    int64_t *res = mxCalloc(n == 0U ? 1U : n, sizeof(int64_t));
    for (size_t k = 0; k < n; ++k) {
        res[k] = whole_i64(data[k]);
    }
    return res;
}

static mxArray *ints_out(const int64_t *values, size_t rows, size_t cols)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
    double *out = mxGetPr(res);
    for (size_t k = 0; k < rows * cols; ++k) {
        out[k] = narrow(values[k]);
    }
    return res;
}

static int32_t flag_out(mxArray *res[], int32_t flag, int32_t code)
{
    res[0] = mxCreateDoubleScalar(code == 0 ? (double)flag : 0.0);
    return code;
}

static int32_t h_is_hurwitz(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_hurwitz(ints_in(args[0], 4U), &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t h_is_integral_octonion(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_integral_octonion((size_t)count_in(args[0]), ints_in(args[1], 8U), &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t h_hurwitz_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_mul(ints_in(args[0], 4U), ints_in(args[1], 4U), out, detail);
    res[0] = ints_out(out, code == 0 ? 4U : 0U, 1U);
    return code;
}

static int32_t h_hurwitz_norm(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out = 0;
    const int32_t code = rm_algebras_hurwitz_norm(ints_in(args[0], 4U), &out, detail);
    res[0] = mxCreateDoubleScalar(narrow(out));
    return code;
}

static int32_t h_integral_octonion_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const int32_t code = rm_algebras_integral_octonion_mul((size_t)count_in(args[0]), ints_in(args[1], 8U),
                                                           ints_in(args[2], 8U), out, detail);
    res[0] = ints_out(out, code == 0 ? 8U : 0U, 1U);
    return code;
}

static int32_t h_octonion_norm(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out = 0;
    const int32_t code = rm_algebras_octonion_norm((size_t)count_in(args[0]), ints_in(args[1], 8U), &out, detail);
    res[0] = mxCreateDoubleScalar(narrow(out));
    return code;
}

static int32_t count_out(mxArray *res[], uint64_t out, int32_t code)
{
    res[0] = mxCreateDoubleScalar(narrow((rm_algebras_i128)out));
    return code;
}

static int32_t h_hurwitz_count(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    uint64_t out = 0U;
    const int32_t code = rm_algebras_hurwitz_count(count_in(args[0]), &out, detail);
    return count_out(res, out, code);
}

static int32_t h_octonion_count(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    uint64_t out = 0U;
    const int32_t code = rm_algebras_octonion_count(count_in(args[0]), &out, detail);
    return count_out(res, out, code);
}

typedef struct RmCollect {
    int64_t *buf;
    size_t dim;
    size_t used;
    size_t cap;
} RmCollect;

static void collect_element(const int64_t *element, void *ctx)
{
    RmCollect *col = (RmCollect *)ctx;
    if (col->used < col->cap) {
        (void)memcpy(&col->buf[col->used * col->dim], element, col->dim * sizeof(int64_t));
        col->used += 1U;
    }
}

static int32_t h_hurwitz_for_each(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    const uint64_t n = count_in(args[0]);
    uint64_t total = 0U;
    int32_t code = rm_algebras_hurwitz_count(n, &total, detail);
    if (code == 0 && total > RM_FOR_EACH_LIMIT) {
        fail("overflow", "too many elements for one MATLAB array");
    }
    RmCollect col = {mxCalloc(total + 1U, 4U * sizeof(int64_t)), 4U, 0U, (size_t)total};
    if (code == 0) {
        code = rm_algebras_hurwitz_for_each(n, collect_element, &col, detail);
    }
    res[0] = ints_out(col.buf, code == 0 ? 4U : 0U, code == 0 ? col.used : 0U);
    return code;
}

static int32_t h_octonion_for_each(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    const size_t order = (size_t)count_in(args[0]);
    const uint64_t n = count_in(args[1]);
    uint64_t total = 0U;
    int32_t code = rm_algebras_octonion_count(n, &total, detail);
    if (code == 0 && total > RM_FOR_EACH_LIMIT) {
        fail("overflow", "too many elements for one MATLAB array");
    }
    RmCollect col = {mxCalloc(total + 1U, 8U * sizeof(int64_t)), 8U, 0U, (size_t)total};
    if (code == 0) {
        code = rm_algebras_octonion_for_each(order, n, collect_element, &col, detail);
    }
    res[0] = ints_out(col.buf, code == 0 ? 8U : 0U, code == 0 ? col.used : 0U);
    return code;
}

static int32_t h_hurwitz_unit(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_unit((size_t)count_in(args[0]), out, detail);
    res[0] = ints_out(out, code == 0 ? 4U : 0U, 1U);
    return code;
}

static int32_t h_octonion_unit(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const int32_t code = rm_algebras_octonion_unit((size_t)count_in(args[0]), (size_t)count_in(args[1]), out, detail);
    res[0] = ints_out(out, code == 0 ? 8U : 0U, 1U);
    return code;
}

static int32_t h_hurwitz_nearest(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_nearest(vector_of(args[0], 4U), out, detail);
    res[0] = ints_out(out, code == 0 ? 4U : 0U, 1U);
    return code;
}

static int32_t h_octonion_nearest(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const int32_t code = rm_algebras_octonion_nearest((size_t)count_in(args[0]), vector_of(args[1], 8U), out, detail);
    res[0] = ints_out(out, code == 0 ? 8U : 0U, 1U);
    return code;
}

/* A 2 by n array of fractions split into numerators and denominators. */
static void fractions_in(const mxArray *arr, size_t n, int64_t *num, int64_t *den)
{
    const double *data = vector_of(arr, 2U * n);
    for (size_t k = 0; k < n; ++k) {
        num[k] = whole_i64(data[2U * k]);
        den[k] = whole_i64(data[(2U * k) + 1U]);
    }
}

static int32_t h_hurwitz_nearest_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t num[4] = {0};
    int64_t den[4] = {1, 1, 1, 1};
    int64_t out[4] = {0};
    fractions_in(args[0], 4U, num, den);
    const int32_t code = rm_algebras_hurwitz_nearest_exact(num, den, out, detail);
    res[0] = ints_out(out, code == 0 ? 4U : 0U, 1U);
    return code;
}

static int32_t h_octonion_nearest_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t num[8] = {0};
    int64_t den[8] = {1, 1, 1, 1, 1, 1, 1, 1};
    int64_t out[8] = {0};
    fractions_in(args[1], 8U, num, den);
    const int32_t code = rm_algebras_octonion_nearest_exact((size_t)count_in(args[0]), num, den, out, detail);
    res[0] = ints_out(out, code == 0 ? 8U : 0U, 1U);
    return code;
}

/* A division with remainder returns a dim by 2 array: the quotient in column 1, the remainder in column 2. */
static mxArray *divrem_out(const int64_t *quot, const int64_t *rem, size_t dim, int32_t code)
{
    int64_t both[16] = {0};
    (void)memcpy(both, quot, dim * sizeof(int64_t));
    (void)memcpy(&both[dim], rem, dim * sizeof(int64_t));
    return ints_out(both, dim, code == 0 ? 2U : 0U);
}

static int32_t h_hurwitz_div_rem_right(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t quot[4] = {0};
    int64_t rem[4] = {0};
    const int32_t code = rm_algebras_hurwitz_div_rem_right(ints_in(args[0], 4U), ints_in(args[1], 4U), quot, rem, detail);
    res[0] = divrem_out(quot, rem, 4U, code);
    return code;
}

static int32_t h_hurwitz_div_rem_left(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t quot[4] = {0};
    int64_t rem[4] = {0};
    const int32_t code = rm_algebras_hurwitz_div_rem_left(ints_in(args[0], 4U), ints_in(args[1], 4U), quot, rem, detail);
    res[0] = divrem_out(quot, rem, 4U, code);
    return code;
}

static int32_t h_octonion_div_rem_right(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t quot[8] = {0};
    int64_t rem[8] = {0};
    const int32_t code = rm_algebras_octonion_div_rem_right((size_t)count_in(args[0]), ints_in(args[1], 8U),
                                                            ints_in(args[2], 8U), quot, rem, detail);
    res[0] = divrem_out(quot, rem, 8U, code);
    return code;
}

static int32_t h_octonion_div_rem_left(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t quot[8] = {0};
    int64_t rem[8] = {0};
    const int32_t code = rm_algebras_octonion_div_rem_left((size_t)count_in(args[0]), ints_in(args[1], 8U),
                                                           ints_in(args[2], 8U), quot, rem, detail);
    res[0] = divrem_out(quot, rem, 8U, code);
    return code;
}

/* Zero divisors to dimension 64 and octonion symmetries. Signatures are gamma lists as above;
 * a side is 0 (left) or 1 (right); an 8 by 8 matrix is a MATLAB matrix; a list of matrices is an
 * 8 by 8 by K array. */
#define RM_ZD_MAX_DIM 64U

static int32_t side_in(const mxArray *arr)
{
    const double value = real_scalar(arr);
    if (value != 0.0 && value != 1.0) {
        fail("invalid_input", "a side is 0 (left) or 1 (right)");
    }
    return (int32_t)value;
}

static mxArray *matrices_out(const double *rows, size_t count, int ok)
{
    const mwSize dims[3] = {8, 8, (mwSize)(ok ? count : 0U)};
    mxArray *res = mxCreateNumericArray(3, dims, mxDOUBLE_CLASS, mxREAL);
    double *out = mxGetPr(res);
    for (size_t k = 0; ok && k < count; ++k) {
        for (size_t i = 0; i < 8U; ++i) {
            for (size_t j = 0; j < 8U; ++j) {
                out[(k * 64U) + (j * 8U) + i] = rows[(k * 64U) + (i * 8U) + j];
            }
        }
    }
    return res;
}

static double *int_matrix_rows(const mxArray *arr)
{
    double *rows = matrix_rows(arr, 8U);
    for (size_t k = 0; k < 64U; ++k) {
        rows[k] = (double)whole_i64(rows[k]);
    }
    return rows;
}

static int64_t *to_ints(const double *values, size_t n)
{
    int64_t *res = mxCalloc(n, sizeof(int64_t));
    for (size_t k = 0; k < n; ++k) {
        res[k] = (int64_t)values[k];
    }
    return res;
}

static double *from_ints(const int64_t *values, size_t n)
{
    double *res = mxCalloc(n, sizeof(double));
    for (size_t k = 0; k < n; ++k) {
        res[k] = narrow(values[k]);
    }
    return res;
}

static int32_t h_zero_divisor_work_len(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t out = 0U;
    const int32_t code = rm_algebras_zero_divisor_work_len((size_t)count_in(args[0]), &out, detail);
    res[0] = mxCreateDoubleScalar((double)out);
    return code;
}

static int32_t h_is_zero_divisor_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const size_t work_len = dim * dim;
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_zero_divisor_in(sig, sig_len, side_in(args[1]), ints_in(args[2], dim), dim,
                                                        mxCalloc(work_len, sizeof(int64_t)), work_len, &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t h_is_zero_divisor_float_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const size_t work_len = dim * dim;
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_zero_divisor_float_in(sig, sig_len, side_in(args[1]), vector_of(args[2], dim),
                                                              dim, mxCalloc(work_len, sizeof(double)), work_len,
                                                              &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t h_annihilator_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const size_t work_len = dim * dim;
    int64_t *out = mxCalloc(work_len, sizeof(int64_t));
    size_t count = 0U;
    const int32_t code = rm_algebras_annihilator_in(sig, sig_len, side_in(args[1]), ints_in(args[2], dim), dim,
                                                    mxCalloc(work_len, sizeof(int64_t)), work_len, out, work_len,
                                                    &count, detail);
    res[0] = ints_out(out, code == 0 ? dim : 0U, code == 0 ? count : 0U);
    return code;
}

static int32_t h_annihilator_float_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const size_t work_len = dim * dim;
    double *out = mxCalloc(work_len, sizeof(double));
    size_t count = 0U;
    const int32_t code = rm_algebras_annihilator_float_in(sig, sig_len, side_in(args[1]), vector_of(args[2], dim), dim,
                                                          mxCalloc(work_len, sizeof(double)), work_len, out, work_len,
                                                          &count, detail);
    mxArray *mat = mxCreateDoubleMatrix((mwSize)(code == 0 ? dim : 0U), (mwSize)(code == 0 ? count : 0U), mxREAL);
    if (code == 0 && count > 0U) {
        (void)memcpy(mxGetPr(mat), out, dim * count * sizeof(double));
    }
    res[0] = mat;
    return code;
}

static int32_t h_two_term_zero_divisor_count(const mxArray *const args[], mxArray *res[],
                                             RmAlgebrasErrorDetail *detail)
{
    size_t elements = 0U;
    size_t planes = 0U;
    const int32_t code = rm_algebras_two_term_zero_divisor_count((size_t)count_in(args[0]), &elements, &planes, detail);
    res[0] = mxCreateDoubleMatrix(code == 0 ? 2 : 0, 1, mxREAL);
    if (code == 0) {
        mxGetPr(res[0])[0] = (double)elements;
        mxGetPr(res[0])[1] = (double)planes;
    }
    return code;
}

static int32_t h_two_term_zero_divisor_planes(const mxArray *const args[], mxArray *res[],
                                              RmAlgebrasErrorDetail *detail)
{
    const size_t levels = (size_t)count_in(args[0]);
    size_t elements = 0U;
    size_t planes = 0U;
    int32_t code = rm_algebras_two_term_zero_divisor_count(levels, &elements, &planes, detail);
    uint8_t *out = mxCalloc((2U * planes) + 2U, 1U);
    size_t total = 0U;
    if (code == 0) {
        code = rm_algebras_two_term_zero_divisor_planes(levels, out, planes, &total, detail);
    }
    res[0] = mxCreateDoubleMatrix(code == 0 ? 2 : 0, (mwSize)(code == 0 ? planes : 0U), mxREAL);
    for (size_t k = 0; code == 0 && k < 2U * planes; ++k) {
        mxGetPr(res[0])[k] = (double)out[k];
    }
    return code;
}

static int32_t h_annihilator_angles(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code = rm_algebras_annihilator_angles(vector_of(args[0], 16U), 16U, vector_of(args[1], 16U), 16U,
                                                        out, 4U, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static int32_t h_zero_divisor_from_octonions(const mxArray *const args[], mxArray *res[],
                                             RmAlgebrasErrorDetail *detail)
{
    double out[16] = {0.0};
    const int32_t code = rm_algebras_zero_divisor_from_octonions(vector_of(args[0], 7U), 7U, vector_of(args[1], 7U),
                                                                 7U, out, 16U, detail);
    res[0] = column_out(out, code == 0 ? 16U : 0U);
    return code;
}

typedef int32_t (*RmMat2)(const double *a, const double *b, double *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmMat2I)(const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmFlagM)(const double *m, int32_t *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmFlagMI)(const int64_t *m, int32_t *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmScalarM)(const double *m, double *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmMatOf)(const double *u, double *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmMatOfI)(const int64_t *u, int64_t *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmTri)(const double *u, const double *x, const double *y, int32_t *out, RmAlgebrasErrorDetail *detail);
typedef int32_t (*RmTriI)(const int64_t *u, const int64_t *x, const int64_t *y, int32_t *out,
                          RmAlgebrasErrorDetail *detail);

static int32_t sym_matrix2(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmMat2 func)
{
    double out[64] = {0.0};
    const int32_t code = func(vector_of(args[0], 8U), vector_of(args[1], 8U), out, detail);
    res[0] = code == 0 ? matrix_out(out, 8U) : column_out(out, 0U);
    return code;
}

static int32_t sym_matrix2_i(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmMat2I func)
{
    int64_t out[64] = {0};
    const int32_t code = func(ints_in(args[0], 8U), ints_in(args[1], 8U), out, detail);
    res[0] = code == 0 ? matrix_out(from_ints(out, 64U), 8U) : column_out(NULL, 0U);
    return code;
}

static int32_t sym_flag(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmFlagM func)
{
    int32_t flag = 0;
    const int32_t code = func(matrix_rows(args[0], 8U), &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t sym_flag_i(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmFlagMI func)
{
    int32_t flag = 0;
    const int32_t code = func(to_ints(int_matrix_rows(args[0]), 64U), &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t sym_scalar(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmScalarM func)
{
    double out = 0.0;
    const int32_t code = func(matrix_rows(args[0], 8U), &out, detail);
    res[0] = mxCreateDoubleScalar(out);
    return code;
}

static int32_t sym_list(mxArray *res[], const double *rows, size_t count, int32_t code)
{
    res[0] = matrices_out(rows, count, code == 0);
    return code;
}

static int32_t sym_triple(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmMatOf func,
                          size_t count)
{
    double out[192] = {0.0};
    const int32_t code = func(vector_of(args[0], 24U), out, detail);
    return sym_list(res, out, count, code);
}

static int32_t sym_triple_i(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail,
                            RmMatOfI func, size_t count)
{
    int64_t out[192] = {0};
    const int32_t code = func(ints_in(args[0], 24U), out, detail);
    return sym_list(res, from_ints(out, 192U), count, code);
}

static int32_t sym_tri(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmTri func)
{
    int32_t flag = 0;
    const int32_t code = func(vector_of(args[0], 8U), vector_of(args[1], 8U), vector_of(args[2], 8U), &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t sym_tri_i(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail, RmTriI func)
{
    int32_t flag = 0;
    const int32_t code = func(ints_in(args[0], 8U), ints_in(args[1], 8U), ints_in(args[2], 8U), &flag, detail);
    return flag_out(res, flag, code);
}

static int32_t h_derivation_matrix(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_matrix2(a, r, d, rm_algebras_derivation_matrix);
}

static int32_t h_derivation_matrix_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_matrix2_i(a, r, d, rm_algebras_derivation_matrix_i64);
}

static int32_t h_is_derivation(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_flag(a, r, d, rm_algebras_is_derivation);
}

static int32_t h_is_derivation_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_flag_i(a, r, d, rm_algebras_is_derivation_i64);
}

static int32_t h_is_automorphism(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_flag(a, r, d, rm_algebras_is_automorphism);
}

static int32_t h_is_automorphism_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_flag_i(a, r, d, rm_algebras_is_automorphism_i64);
}

static int32_t h_derivation_defect(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_scalar(a, r, d, rm_algebras_derivation_defect);
}

static int32_t h_automorphism_defect(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_scalar(a, r, d, rm_algebras_automorphism_defect);
}

static int32_t h_derivation_basis(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    (void)a;
    double out[896] = {0.0};
    const int32_t code = rm_algebras_derivation_basis(out, d);
    return sym_list(r, out, 14U, code);
}

static int32_t h_derivation_basis_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    (void)a;
    int64_t out[896] = {0};
    const int32_t code = rm_algebras_derivation_basis_i64(out, d);
    return sym_list(r, from_ints(out, 896U), 14U, code);
}

static int32_t h_automorphism_from_triple(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_triple(a, r, d, rm_algebras_automorphism_from_triple, 1U);
}

static int32_t h_automorphism_from_triple_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_triple_i(a, r, d, rm_algebras_automorphism_from_triple_i64, 1U);
}

static int32_t h_automorphism_from_triple_float(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    double out[64] = {0.0};
    const int32_t code = rm_algebras_automorphism_from_triple_float(vector_of(a[0], 24U), real_scalar(a[1]), out, d);
    r[0] = code == 0 ? matrix_out(out, 8U) : column_out(out, 0U);
    return code;
}

static int32_t h_triality_matrices(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    double out[192] = {0.0};
    const int32_t code = rm_algebras_triality_matrices(vector_of(a[0], 8U), out, d);
    return sym_list(r, out, 3U, code);
}

static int32_t h_triality_matrices_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    int64_t out[192] = {0};
    const int32_t code = rm_algebras_triality_matrices_i64(ints_in(a[0], 8U), out, d);
    return sym_list(r, from_ints(out, 192U), 3U, code);
}

static int32_t h_triality_identity_holds(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_tri(a, r, d, rm_algebras_triality_identity_holds);
}

static int32_t h_triality_identity_holds_i64(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return sym_tri_i(a, r, d, rm_algebras_triality_identity_holds_i64);
}

static int32_t h_exp_derivation(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    double out[64] = {0.0};
    double defect = 0.0;
    const int32_t code = rm_algebras_exp_derivation(matrix_rows(a[0], 8U), out, &defect, d);
    r[0] = code == 0 ? matrix_out(out, 8U) : column_out(out, 0U);
    r[1] = mxCreateDoubleScalar(defect);
    return code;
}

static size_t read_large_gammas(const mxArray *arr, int8_t g[16])
{
    size_t len = 0U;
    const double *data = real_data(arr, &len);
    const size_t cap = len <= 16U ? len : 16U;
    for (size_t i = 0U; i < cap; ++i) {
        const double v = data[i];
        if (!isfinite(v) || v < -128.0 || v > 127.0 || v != trunc(v)) {
            g[i] = 2;
        } else {
            g[i] = (int8_t)v;
        }
    }
    return len <= 16U ? len : 13U;
}

static int32_t h_large_work_len(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    const double nv = real_scalar(a[0]);
    if (!isfinite(nv) || nv < 0.0 || nv > RM_WHOLE_LIMIT || nv != trunc(nv)) {
        r[0] = mxCreateDoubleScalar(0.0);
        return 0;
    }
    size_t out = 0U;
    const int32_t code = rm_algebras_large_work_len((size_t)nv, &out, d);
    r[0] = mxCreateDoubleScalar((double)out);
    return code;
}

static int32_t h_large_count(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d, int fast)
{
    int8_t g[16] = {0};
    const size_t glen = read_large_gammas(a[0], g);
    uint64_t out = 0U;
    const int32_t code = fast != 0 ? rm_algebras_large_fast_multiplication_count(g, glen, &out, d)
                                   : rm_algebras_large_multiplication_count(g, glen, &out, d);
    r[0] = mxCreateDoubleScalar((double)out);
    return code;
}

static int32_t h_large_fast_multiplication_count(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return h_large_count(a, r, d, 1);
}

static int32_t h_large_multiplication_count(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return h_large_count(a, r, d, 0);
}

static int32_t h_norm_large(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    int8_t g[16] = {0};
    const size_t glen = read_large_gammas(a[0], g);
    size_t alen = 0U;
    const double *av = real_data(a[1], &alen);
    double out = 0.0;
    const int32_t code = rm_algebras_norm_large(g, glen, av, alen, &out, d);
    r[0] = mxCreateDoubleScalar(out);
    return code;
}

static int32_t h_conj_large(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    int8_t g[16] = {0};
    const size_t glen = read_large_gammas(a[0], g);
    size_t alen = 0U;
    const double *av = real_data(a[1], &alen);
    const size_t dim = (glen >= 1U && glen <= 12U) ? ((size_t)1U << glen) : 1U;
    mxArray *arr = mxCreateDoubleMatrix((mwSize)dim, 1, mxREAL);
    double *out = mxGetPr(arr);
    const int32_t code = rm_algebras_conj_large(g, glen, av, alen, out, dim, d);
    r[0] = arr;
    return code;
}

static int32_t h_mul_large_op(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d, int mode)
{
    int8_t g[16] = {0};
    const size_t glen = read_large_gammas(a[0], g);
    size_t alen = 0U;
    size_t blen = 0U;
    const double *av = real_data(a[1], &alen);
    const double *bv = real_data(a[2], &blen);
    const size_t dim = (glen >= 1U && glen <= 12U) ? ((size_t)1U << glen) : 1U;
    mxArray *arr = mxCreateDoubleMatrix((mwSize)dim, 1, mxREAL);
    double *out = mxGetPr(arr);
    int32_t code = 0;
    if (mode == 2) {
        code = rm_algebras_mul_large_direct(g, glen, av, alen, bv, blen, out, dim, d);
    } else {
        size_t wlen = 0U;
        (void)rm_algebras_large_work_len(dim, &wlen, d);
        if (wlen == 0U) {
            wlen = 1U;
        }
        double *work = (double *)mxCalloc(wlen, sizeof(double));
        code = mode == 1
                   ? rm_algebras_mul_large_fast(g, glen, av, alen, bv, blen, out, dim, work, wlen, d)
                   : rm_algebras_mul_large(g, glen, av, alen, bv, blen, out, dim, work, wlen, d);
        mxFree(work);
    }
    r[0] = arr;
    return code;
}

static int32_t h_mul_large(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return h_mul_large_op(a, r, d, 0);
}

static int32_t h_mul_large_fast(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return h_mul_large_op(a, r, d, 1);
}

static int32_t h_mul_large_direct(const mxArray *const a[], mxArray *r[], RmAlgebrasErrorDetail *d)
{
    return h_mul_large_op(a, r, d, 2);
}

/* A count from a real scalar: a whole number from 0 to the limit of exact doubles. */
static size_t count_scalar(const mxArray *arr)
{
    const double value = real_scalar(arr);
    if (!(value >= 0.0 && value <= RM_WHOLE_LIMIT && value == floor(value))) {
        fail("invalid_input", "a count must be a whole number");
        return 0U;
    }
    return (size_t)value;
}

/* Step codes from a real vector: each one a whole number that fits int32_t. */
static int32_t *steps_in(const mxArray *arr, size_t *len)
{
    const double *data = real_data(arr, len);
    int32_t *steps = mxCalloc(*len == 0U ? 1U : *len, sizeof(int32_t));
    for (size_t k = 0; k < *len; ++k) {
        if (!(data[k] >= -2147483648.0 && data[k] <= 2147483647.0 && data[k] == floor(data[k]))) {
            fail("invalid_input", "a step must be a whole number");
            return steps;
        }
        steps[k] = (int32_t)data[k];
    }
    return steps;
}

static mxArray *steps_out(const int32_t *steps, size_t n)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    double *out = mxGetPr(res);
    for (size_t k = 0; k < n; ++k) {
        out[k] = (double)steps[k];
    }
    return res;
}

static int32_t h_bracketing_length(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t out = 0U;
    const int32_t code = rm_algebras_bracketing_length(count_scalar(args[0]), &out, detail);
    const double value = (double)out;
    res[0] = column_out(&value, code == 0 ? 1U : 0U);
    return code;
}

static int32_t h_check_expression(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t len = 0U;
    const int32_t *steps = steps_in(args[0], &len);
    size_t stack = 0U;
    const int32_t code = rm_algebras_check_expression(steps, len, count_scalar(args[1]), &stack, detail);
    const double value = (double)stack;
    res[0] = column_out(&value, code == 0 ? 1U : 0U);
    return code;
}

typedef int32_t (*RmBracketFn)(size_t n, int32_t *out, size_t out_len, size_t *written,
                               RmAlgebrasErrorDetail *detail);

static int32_t bracketing_of(RmBracketFn fn, const mxArray *arg, mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    const size_t n = count_scalar(arg);
    size_t cap = 0U;
    int32_t code = rm_algebras_bracketing_length(n, &cap, detail);
    if (code != 0) {
        res[0] = steps_out(NULL, 0U);
        return code;
    }
    int32_t *out = mxCalloc(cap, sizeof(int32_t));
    size_t written = 0U;
    code = fn(n, out, cap, &written, detail);
    res[0] = steps_out(out, code == 0 ? written : 0U);
    return code;
}

static int32_t h_left_bracketing(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return bracketing_of(rm_algebras_left_bracketing, args[0], res, detail);
}

static int32_t h_right_bracketing(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return bracketing_of(rm_algebras_right_bracketing, args[0], res, detail);
}

static int32_t h_balanced_bracketing(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return bracketing_of(rm_algebras_balanced_bracketing, args[0], res, detail);
}

static int32_t h_bracketing_count(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    uint64_t out = 0U;
    const int32_t code = rm_algebras_bracketing_count(count_scalar(args[0]), &out, detail);
    const double value = (double)out;
    res[0] = column_out(&value, code == 0 ? 1U : 0U);
    return code;
}

static int32_t h_next_bracketing(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t len = 0U;
    int32_t *word = steps_in(args[0], &len);
    int32_t more = 0;
    const int32_t code = rm_algebras_next_bracketing(word, len, &more, detail);
    res[0] = steps_out(word, code == 0 ? len : 0U);
    const double flag = (double)more;
    res[1] = column_out(&flag, 1U);
    return code;
}

/* Many intervals are one 2 by (count * 2^n) array: a column for each interval. */
static int32_t h_conj_interval(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasInterval *a = intervals_in(args[1], dim);
    RmAlgebrasInterval *out = mxCalloc(dim, sizeof(RmAlgebrasInterval));
    const int32_t code = rm_algebras_conj_interval(sig, sig_len, a, dim, out, dim, detail);
    res[0] = intervals_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_associator_interval(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const RmAlgebrasInterval *a = intervals_in(args[1], dim);
    const RmAlgebrasInterval *b = intervals_in(args[2], dim);
    const RmAlgebrasInterval *c = intervals_in(args[3], dim);
    RmAlgebrasInterval *out = mxCalloc(dim, sizeof(RmAlgebrasInterval));
    const int32_t code = rm_algebras_associator_interval(sig, sig_len, a, dim, b, dim, c, dim, out, dim, detail);
    res[0] = intervals_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_evaluate_interval(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    size_t steps_len = 0U;
    const int32_t *steps = steps_in(args[1], &steps_len);
    const size_t count = count_scalar(args[3]);
    const RmAlgebrasInterval *inputs = intervals_in(args[2], count * dim);
    RmAlgebrasInterval *out = mxCalloc(dim, sizeof(RmAlgebrasInterval));
    const int32_t code = rm_algebras_evaluate_interval(sig, sig_len, steps, steps_len, inputs, count * dim,
                                                       count, out, dim, detail);
    res[0] = intervals_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_product_all_orders_interval(const mxArray *const args[], mxArray *res[],
                                             RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t sig_len = read_sig(args[0], sig);
    const size_t dim = (size_t)1U << sig_len;
    const size_t count = count_scalar(args[2]);
    const RmAlgebrasInterval *factors = intervals_in(args[1], count * dim);
    RmAlgebrasInterval *out = mxCalloc(dim, sizeof(RmAlgebrasInterval));
    const int32_t code = rm_algebras_product_all_orders_interval(sig, sig_len, factors, count * dim, count,
                                                                 out, dim, detail);
    res[0] = intervals_out(out, code == 0 ? dim : 0U);
    return code;
}

static int32_t h_rotation_from_matrix(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code = rm_algebras_rotation_from_matrix(matrix_rows(args[0], 3U), out, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static int32_t h_to_axis_angle(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double axis[3] = {0.0};
    double angle = 0.0;
    const int32_t code = rm_algebras_to_axis_angle(vector_of(args[0], 4U), axis, &angle, detail);
    res[0] = column_out(axis, code == 0 ? 3U : 0U);
    res[1] = column_out(&angle, code == 0 ? 1U : 0U);
    return code;
}

static int32_t h_from_rotation_vector(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code = rm_algebras_from_rotation_vector(vector_of(args[0], 3U), out, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static int32_t h_to_rotation_vector(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[3] = {0.0};
    const int32_t code = rm_algebras_to_rotation_vector(vector_of(args[0], 4U), out, detail);
    res[0] = column_out(out, code == 0 ? 3U : 0U);
    return code;
}

/* An Euler order: a whole number; the C library refuses a value out of range. */
static int32_t order_scalar(const mxArray *arr)
{
    const double value = real_scalar(arr);
    if (!(value >= -1.0 && value <= 1000.0 && value == floor(value))) {
        fail("invalid_input", "an Euler order must be a whole number");
        return -1;
    }
    return (int32_t)value;
}

static int32_t h_from_euler(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code = rm_algebras_from_euler(vector_of(args[0], 3U), order_scalar(args[1]), out, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static int32_t h_to_euler(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double angles[3] = {0.0};
    int32_t gimbal = 0;
    const int32_t code =
        rm_algebras_to_euler(vector_of(args[0], 4U), order_scalar(args[1]), angles, &gimbal, detail);
    res[0] = column_out(angles, code == 0 ? 3U : 0U);
    const double flag = (double)gimbal;
    res[1] = column_out(&flag, code == 0 ? 1U : 0U);
    return code;
}

static int32_t h_mean_rotation(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t weights_len = 0U;
    const double *weights = real_data(args[1], &weights_len);
    const double *quaternions = vector_of(args[0], 4U * weights_len);
    double out[4] = {0.0};
    const int32_t code = rm_algebras_mean_rotation(quaternions, weights, weights_len, out, detail);
    res[0] = column_out(out, code == 0 ? 4U : 0U);
    return code;
}

static const RmExactEntry exact_table[] = {
    {"bracketing_length", 1U, 1, h_bracketing_length},
    {"check_expression", 2U, 1, h_check_expression},
    {"left_bracketing", 1U, 1, h_left_bracketing},
    {"right_bracketing", 1U, 1, h_right_bracketing},
    {"balanced_bracketing", 1U, 1, h_balanced_bracketing},
    {"bracketing_count", 1U, 1, h_bracketing_count},
    {"next_bracketing", 1U, 2, h_next_bracketing},
    {"conj_interval", 2U, 1, h_conj_interval},
    {"associator_interval", 4U, 1, h_associator_interval},
    {"evaluate_interval", 4U, 1, h_evaluate_interval},
    {"product_all_orders_interval", 3U, 1, h_product_all_orders_interval},
    {"rotation_from_matrix", 1U, 1, h_rotation_from_matrix},
    {"to_axis_angle", 1U, 2, h_to_axis_angle},
    {"from_rotation_vector", 1U, 1, h_from_rotation_vector},
    {"to_rotation_vector", 1U, 1, h_to_rotation_vector},
    {"from_euler", 2U, 1, h_from_euler},
    {"to_euler", 2U, 2, h_to_euler},
    {"mean_rotation", 2U, 1, h_mean_rotation},
    {"ratio_new", 2U, 1, h_ratio_new},
    {"ratio_inverse", 2U, 1, h_ratio_inverse},
    {"exact_mul", 3U, 1, h_exact_mul},
    {"exact_conj", 2U, 1, h_exact_conj},
    {"exact_norm", 2U, 1, h_exact_norm},
    {"big_ratio_normalize", 1U, 1, h_big_normalize},
    {"big_ratio_quotient", 2U, 1, h_big_quotient},
    {"interval_mul", 3U, 1, h_interval_mul},
    {"interval_inverse", 2U, 1, h_interval_inverse},
    {"interval_norm", 2U, 1, h_interval_norm},
    {"quaternion_mul", 2U, 1, h_quaternion_mul},
    {"octonion_mul", 2U, 1, h_octonion_mul},
    {"split_octonion_mul", 2U, 1, h_split_octonion_mul},
    {"rotate", 2U, 1, h_rotate},
    {"rotation_to_matrix", 1U, 1, h_rotation_to_matrix},
    {"from_axis_angle", 2U, 1, h_from_axis_angle},
    {"angle_between", 2U, 1, h_angle_between},
    {"slerp", 3U, 1, h_slerp},
    {"rotate_u", 4U, 2, h_rotate_u},
    {"compose_u", 4U, 2, h_compose_u},
    {"inverse_rotation_u", 2U, 2, h_inverse_rotation_u},
    {"mul_u", 5U, 2, h_mul_u},
    {"associator_exact", 4U, 1, h_associator_exact},
    {"inverse_exact", 2U, 1, h_inverse_exact},
    {"div_right_exact", 3U, 1, h_div_right_exact},
    {"div_left_exact", 3U, 1, h_div_left_exact},
    {"zero_divisor_quartic", 1U, 1, h_zero_divisor_quartic},
    {"left_determinant", 1U, 1, h_left_determinant},
    {"div_right_u", 5U, 2, h_div_right_u},
    {"div_left_u", 5U, 2, h_div_left_u},
    {"evaluate_u", 4U, 2, h_evaluate_u},
    {"octonion_table_product", 3U, 1, h_octonion_table_product},
    {"is_hurwitz", 1U, 1, h_is_hurwitz},
    {"is_integral_octonion", 2U, 1, h_is_integral_octonion},
    {"hurwitz_mul", 2U, 1, h_hurwitz_mul},
    {"hurwitz_norm", 1U, 1, h_hurwitz_norm},
    {"integral_octonion_mul", 3U, 1, h_integral_octonion_mul},
    {"octonion_norm", 2U, 1, h_octonion_norm},
    {"hurwitz_count", 1U, 1, h_hurwitz_count},
    {"octonion_count", 1U, 1, h_octonion_count},
    {"hurwitz_for_each", 1U, 1, h_hurwitz_for_each},
    {"octonion_for_each", 2U, 1, h_octonion_for_each},
    {"hurwitz_unit", 1U, 1, h_hurwitz_unit},
    {"octonion_unit", 2U, 1, h_octonion_unit},
    {"hurwitz_nearest", 1U, 1, h_hurwitz_nearest},
    {"hurwitz_nearest_exact", 1U, 1, h_hurwitz_nearest_exact},
    {"octonion_nearest", 2U, 1, h_octonion_nearest},
    {"octonion_nearest_exact", 2U, 1, h_octonion_nearest_exact},
    {"hurwitz_div_rem_right", 2U, 1, h_hurwitz_div_rem_right},
    {"hurwitz_div_rem_left", 2U, 1, h_hurwitz_div_rem_left},
    {"octonion_div_rem_right", 3U, 1, h_octonion_div_rem_right},
    {"octonion_div_rem_left", 3U, 1, h_octonion_div_rem_left},
    {"zero_divisor_work_len", 1U, 1, h_zero_divisor_work_len},
    {"is_zero_divisor_in", 3U, 1, h_is_zero_divisor_in},
    {"is_zero_divisor_float_in", 3U, 1, h_is_zero_divisor_float_in},
    {"annihilator_in", 3U, 1, h_annihilator_in},
    {"annihilator_float_in", 3U, 1, h_annihilator_float_in},
    {"two_term_zero_divisor_count", 1U, 1, h_two_term_zero_divisor_count},
    {"two_term_zero_divisor_planes", 1U, 1, h_two_term_zero_divisor_planes},
    {"annihilator_angles", 2U, 1, h_annihilator_angles},
    {"zero_divisor_from_octonions", 2U, 1, h_zero_divisor_from_octonions},
    {"derivation_matrix", 2U, 1, h_derivation_matrix},
    {"is_derivation", 1U, 1, h_is_derivation},
    {"is_automorphism", 1U, 1, h_is_automorphism},
    {"derivation_basis", 0U, 1, h_derivation_basis},
    {"automorphism_from_triple", 1U, 1, h_automorphism_from_triple},
    {"triality_matrices", 1U, 1, h_triality_matrices},
    {"triality_identity_holds", 3U, 1, h_triality_identity_holds},
    {"derivation_matrix_i64", 2U, 1, h_derivation_matrix_i64},
    {"is_derivation_i64", 1U, 1, h_is_derivation_i64},
    {"is_automorphism_i64", 1U, 1, h_is_automorphism_i64},
    {"derivation_basis_i64", 0U, 1, h_derivation_basis_i64},
    {"automorphism_from_triple_i64", 1U, 1, h_automorphism_from_triple_i64},
    {"triality_matrices_i64", 1U, 1, h_triality_matrices_i64},
    {"triality_identity_holds_i64", 3U, 1, h_triality_identity_holds_i64},
    {"derivation_defect", 1U, 1, h_derivation_defect},
    {"automorphism_defect", 1U, 1, h_automorphism_defect},
    {"automorphism_from_triple_float", 2U, 1, h_automorphism_from_triple_float},
    {"exp_derivation", 1U, 2, h_exp_derivation},
    {"large_work_len", 1U, 1, h_large_work_len},
    {"mul_large", 3U, 1, h_mul_large},
    {"mul_large_fast", 3U, 1, h_mul_large_fast},
    {"mul_large_direct", 3U, 1, h_mul_large_direct},
    {"conj_large", 2U, 1, h_conj_large},
    {"norm_large", 2U, 1, h_norm_large},
    {"large_fast_multiplication_count", 1U, 1, h_large_fast_multiplication_count},
    {"large_multiplication_count", 1U, 1, h_large_multiplication_count},
};

#define RM_EXACT_LEN (sizeof exact_table / sizeof exact_table[0])

static void list_functions(mxArray *plhs[])
{
    plhs[0] = mxCreateCellMatrix(1, RM_EXACT_LEN);
    for (size_t i = 0; i < RM_EXACT_LEN; ++i) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(exact_table[i].name));
    }
}

static void run_entry(const RmExactEntry *ent, int nrhs, const mxArray *prhs[], int nlhs, mxArray *plhs[])
{
    if ((size_t)nrhs - 1U != ent->nargs) {
        fail("invalid_input", "wrong number of inputs");
        return;
    }
    mxArray *res[2] = {NULL, NULL};
    RmAlgebrasErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t code = ent->call(&prhs[1], res, &detail);
    if (code != 0) {
        fail_code(code, &detail, ent->nouts == 1 ? nlhs : 1, plhs);
        return;
    }
    plhs[0] = res[0];
    if (nlhs > 1) {
        plhs[1] = ent->nouts == 2 ? res[1] : mxCreateDoubleMatrix(0, 0, mxREAL);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "usage: ricemath_algebras_exact_mex(name, inputs...)");
        return;
    }
    if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
        return;
    }
    for (size_t i = 0; i < RM_EXACT_LEN; ++i) {
        if (strcmp(exact_table[i].name, name) == 0) {
            run_entry(&exact_table[i], nrhs, prhs, nlhs, plhs);
            return;
        }
    }
    fail("invalid_input", "unknown function name");
}
