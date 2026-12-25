/* MEX gateway of the integral quaternion and octonion, zero divisor and octonion symmetry functions.
 * Call: ricemath_algebras_octonion_mex('functions') or (name, arg1, ...).
 * An integral element travels as a real array of whole numbers (doubled coordinates: the value 1/2
 * is 1) below 2^53 in magnitude; a matrix is 8 by 8 in the MATLAB layout (the C library takes rows).
 * A function with one result may return the error as a second output; a function with two results
 * throws its errors. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include <mex.h>

#include "ricemath_algebras.h"
#include "ricemath_algebras_octonion.h"

#define RM_ID_PREFIX "ricemath:algebras:"
#define RM_MAX_SIG 6U
#define RM_WHOLE_LIMIT 9007199254740992.0
#define RM_ZERO_LEN 8192U
#define RM_N8 ((size_t)8U)
#define RM_M8 ((size_t)64U)

typedef int32_t (*RmHandler)(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail);

typedef struct RmOctEntry {
    const char *name;
    size_t nargs;
    int nouts;
    RmHandler call;
} RmOctEntry;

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

static const double *vector_of(const mxArray *arr, size_t want)
{
    size_t len = 0U;
    const double *data = real_data(arr, &len);
    if (len != want) {
        fail("invalid_input", "an input has the wrong number of elements");
    }
    return data;
}

/* A whole number from 0 to 2^53 (a count, an order, an index, a side code or a number of levels). */
static size_t count_of(const mxArray *arr)
{
    const double value = real_scalar(arr);
    if (!(value >= 0.0 && value <= RM_WHOLE_LIMIT && value == floor(value))) {
        fail("invalid_input", "a count, order, index, side or level must be a whole number");
        return 0U;
    }
    return (size_t)value;
}

static int32_t side_of(const mxArray *arr)
{
    const size_t side = count_of(arr);
    if (side > 1U) {
        fail("invalid_input", "the side is 0 (left) or 1 (right)");
    }
    return (int32_t)side;
}

static size_t sig_of(const mxArray *arr, int8_t sig[RM_MAX_SIG])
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

/* n whole numbers of magnitude at most 2^53, as int64_t. */
static int64_t *ints_in(const mxArray *arr, size_t n)
{
    const double *data = vector_of(arr, n);
    int64_t *res = mxCalloc(n == 0U ? 1U : n, sizeof(int64_t));
    for (size_t k = 0; k < n; ++k) {
        if (!(fabs(data[k]) <= RM_WHOLE_LIMIT) || data[k] != floor(data[k])) {
            fail("invalid_input", "an integral coordinate must be a whole number below 2^53");
            return res;
        }
        res[k] = (int64_t)data[k];
    }
    return res;
}

static double *floats_in(const mxArray *arr, size_t n)
{
    const double *data = vector_of(arr, n);
    double *res = mxCalloc(n == 0U ? 1U : n, sizeof(double));
    (void)memcpy(res, data, n * sizeof(double));
    return res;
}

static mxArray *ints_out(const int64_t *values, size_t rows, size_t cols)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
    double *out = mxGetPr(res);
    for (size_t k = 0; k < rows * cols; ++k) {
        if (values[k] > (int64_t)RM_WHOLE_LIMIT || values[k] < -(int64_t)RM_WHOLE_LIMIT) {
            fail("overflow", "a result coordinate does not fit a double");
            return res;
        }
        out[k] = (double)values[k];
    }
    return res;
}

static mxArray *floats_out(const double *values, size_t rows, size_t cols)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
    if (rows * cols > 0U) {
        (void)memcpy(mxGetPr(res), values, rows * cols * sizeof(double));
    }
    return res;
}

/* Matrices: 8 by 8, MATLAB column order outside and rows inside the C library. */
static void i64_rows(const int64_t *cols, int64_t *rows)
{
    for (size_t i = 0; i < RM_N8; ++i) {
        for (size_t j = 0; j < RM_N8; ++j) {
            rows[(i * RM_N8) + j] = cols[(j * RM_N8) + i];
        }
    }
}

static void f64_rows(const double *cols, double *rows)
{
    for (size_t i = 0; i < RM_N8; ++i) {
        for (size_t j = 0; j < RM_N8; ++j) {
            rows[(i * RM_N8) + j] = cols[(j * RM_N8) + i];
        }
    }
}

/* A stack of `count` matrices (rows inside) as an 8 by 8 by count array. */
static mxArray *stack_out(const double *rows, size_t count)
{
    const mwSize dims[3] = {8, 8, (mwSize)count};
    mxArray *res = mxCreateNumericArray(3, dims, mxDOUBLE_CLASS, mxREAL);
    double *out = mxGetPr(res);
    for (size_t s = 0; s < count; ++s) {
        for (size_t i = 0; i < RM_N8; ++i) {
            for (size_t j = 0; j < RM_N8; ++j) {
                out[(s * RM_M8) + (j * RM_N8) + i] = rows[(s * RM_M8) + (i * RM_N8) + j];
            }
        }
    }
    return res;
}

/* The same stack from whole numbers; the values must fit a double. */
static mxArray *stack_i64_out(const int64_t *rows, size_t count)
{
    double *values = mxCalloc(count * RM_M8, sizeof(double));
    for (size_t k = 0; k < count * RM_M8; ++k) {
        if (rows[k] > (int64_t)RM_WHOLE_LIMIT || rows[k] < -(int64_t)RM_WHOLE_LIMIT) {
            fail("overflow", "a result coordinate does not fit a double");
            break;
        }
        values[k] = (double)rows[k];
    }
    return stack_out(values, count);
}

static mxArray *flag_out(int32_t flag)
{
    return mxCreateLogicalScalar(flag != 0);
}

static mxArray *i64_matrix_out(const int64_t *rows)
{
    return stack_i64_out(rows, 1U);
}

static mxArray *f64_matrix_out(const double *rows)
{
    return stack_out(rows, 1U);
}

static size_t octonion_order(const mxArray *arr)
{
    return count_of(arr);
}

/* ---- integral quaternions and octonions ---- */

static int32_t h_is_hurwitz(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_hurwitz(ints_in(args[0], 4U), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_is_integral_octonion(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const size_t order = octonion_order(args[0]);
    const int32_t code = rm_algebras_is_integral_octonion(order, ints_in(args[1], 8U), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_hurwitz_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_mul(ints_in(args[0], 4U), ints_in(args[1], 4U), out, detail);
    res[0] = ints_out(out, 4U, 1U);
    return code;
}

static int32_t h_hurwitz_norm(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out = 0;
    const int32_t code = rm_algebras_hurwitz_norm(ints_in(args[0], 4U), &out, detail);
    res[0] = ints_out(&out, 1U, 1U);
    return code;
}

static int32_t h_integral_octonion_mul(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const size_t order = octonion_order(args[0]);
    const int32_t code =
        rm_algebras_integral_octonion_mul(order, ints_in(args[1], 8U), ints_in(args[2], 8U), out, detail);
    res[0] = ints_out(out, 8U, 1U);
    return code;
}

static int32_t h_octonion_norm(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out = 0;
    const size_t order = octonion_order(args[0]);
    const int32_t code = rm_algebras_octonion_norm(order, ints_in(args[1], 8U), &out, detail);
    res[0] = ints_out(&out, 1U, 1U);
    return code;
}

static int32_t h_hurwitz_count(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    uint64_t out = 0U;
    const int32_t code = rm_algebras_hurwitz_count((uint64_t)count_of(args[0]), &out, detail);
    res[0] = mxCreateDoubleScalar((double)out);
    return code;
}

static int32_t h_octonion_count(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    uint64_t out = 0U;
    const int32_t code = rm_algebras_octonion_count((uint64_t)count_of(args[0]), &out, detail);
    res[0] = mxCreateDoubleScalar((double)out);
    return code;
}

static int32_t h_hurwitz_unit(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_unit(count_of(args[0]), out, detail);
    res[0] = ints_out(out, 4U, 1U);
    return code;
}

static int32_t h_octonion_unit(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const size_t order = octonion_order(args[0]);
    const int32_t code = rm_algebras_octonion_unit(order, count_of(args[1]), out, detail);
    res[0] = ints_out(out, 8U, 1U);
    return code;
}

static int32_t h_hurwitz_nearest(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_nearest(floats_in(args[0], 4U), out, detail);
    res[0] = ints_out(out, 4U, 1U);
    return code;
}

static int32_t h_hurwitz_nearest_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[4] = {0};
    const int32_t code = rm_algebras_hurwitz_nearest_exact(ints_in(args[0], 4U), ints_in(args[1], 4U), out, detail);
    res[0] = ints_out(out, 4U, 1U);
    return code;
}

static int32_t h_octonion_nearest(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const size_t order = octonion_order(args[0]);
    const int32_t code = rm_algebras_octonion_nearest(order, floats_in(args[1], 8U), out, detail);
    res[0] = ints_out(out, 8U, 1U);
    return code;
}

static int32_t h_octonion_nearest_exact(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[8] = {0};
    const size_t order = octonion_order(args[0]);
    const int32_t code =
        rm_algebras_octonion_nearest_exact(order, ints_in(args[1], 8U), ints_in(args[2], 8U), out, detail);
    res[0] = ints_out(out, 8U, 1U);
    return code;
}

static int32_t div_rem4(int32_t (*call)(const int64_t *, const int64_t *, int64_t *, int64_t *,
                                        RmAlgebrasErrorDetail *),
                        const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t quotient[4] = {0};
    int64_t remainder[4] = {0};
    const int32_t code = call(ints_in(args[0], 4U), ints_in(args[1], 4U), quotient, remainder, detail);
    res[0] = ints_out(quotient, 4U, 1U);
    res[1] = ints_out(remainder, 4U, 1U);
    return code;
}

static int32_t h_hurwitz_div_rem_right(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return div_rem4(rm_algebras_hurwitz_div_rem_right, args, res, detail);
}

static int32_t h_hurwitz_div_rem_left(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return div_rem4(rm_algebras_hurwitz_div_rem_left, args, res, detail);
}

static int32_t div_rem8(int32_t (*call)(size_t, const int64_t *, const int64_t *, int64_t *, int64_t *,
                                        RmAlgebrasErrorDetail *),
                        const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t quotient[8] = {0};
    int64_t remainder[8] = {0};
    const size_t order = octonion_order(args[0]);
    const int32_t code = call(order, ints_in(args[1], 8U), ints_in(args[2], 8U), quotient, remainder, detail);
    res[0] = ints_out(quotient, 8U, 1U);
    res[1] = ints_out(remainder, 8U, 1U);
    return code;
}

static int32_t h_octonion_div_rem_right(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return div_rem8(rm_algebras_octonion_div_rem_right, args, res, detail);
}

static int32_t h_octonion_div_rem_left(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    return div_rem8(rm_algebras_octonion_div_rem_left, args, res, detail);
}

/* ---- zero divisors to dimension 64 ---- */

static int32_t h_zero_divisor_work_len(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t out = 0U;
    const int32_t code = rm_algebras_zero_divisor_work_len(count_of(args[0]), &out, detail);
    res[0] = mxCreateDoubleScalar((double)out);
    return code;
}

/* The work length for the signature, or a failure when the signature is too long to size. */
static size_t work_for(size_t levels)
{
    size_t work = 0U;
    RmAlgebrasErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    if (rm_algebras_zero_divisor_work_len(levels, &work, &detail) != 0) {
        fail("invalid_input", "the signature has too many gammas");
    }
    return work;
}

static int32_t h_is_zero_divisor_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t levels = sig_of(args[0], sig);
    const int32_t side = side_of(args[1]);
    const size_t dim = (size_t)1U << levels;
    const size_t work = work_for(levels);
    int64_t *wbuf = mxCalloc(work, sizeof(int64_t));
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_zero_divisor_in(sig, levels, side, ints_in(args[2], dim), dim, wbuf, work,
                                                        &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_is_zero_divisor_float_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t levels = sig_of(args[0], sig);
    const int32_t side = side_of(args[1]);
    const size_t dim = (size_t)1U << levels;
    const size_t work = work_for(levels);
    double *wbuf = mxCalloc(work, sizeof(double));
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_zero_divisor_float_in(sig, levels, side, floats_in(args[2], dim), dim, wbuf,
                                                              work, &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

/* The basis vectors are the columns of a dim by count matrix. */
static int32_t h_annihilator_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t levels = sig_of(args[0], sig);
    const int32_t side = side_of(args[1]);
    const size_t dim = (size_t)1U << levels;
    const size_t work = work_for(levels);
    int64_t *wbuf = mxCalloc(work, sizeof(int64_t));
    int64_t *out = mxCalloc(dim * dim, sizeof(int64_t));
    size_t count = 0U;
    const int32_t code = rm_algebras_annihilator_in(sig, levels, side, ints_in(args[2], dim), dim, wbuf, work, out,
                                                    dim * dim, &count, detail);
    res[0] = ints_out(out, dim, count);
    return code;
}

static int32_t h_annihilator_float_in(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int8_t sig[RM_MAX_SIG] = {0};
    const size_t levels = sig_of(args[0], sig);
    const int32_t side = side_of(args[1]);
    const size_t dim = (size_t)1U << levels;
    const size_t work = work_for(levels);
    double *wbuf = mxCalloc(work, sizeof(double));
    double *out = mxCalloc(dim * dim, sizeof(double));
    size_t count = 0U;
    const int32_t code = rm_algebras_annihilator_float_in(sig, levels, side, floats_in(args[2], dim), dim, wbuf,
                                                          work, out, dim * dim, &count, detail);
    res[0] = floats_out(out, dim, count);
    return code;
}

static int32_t h_two_term_count(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    size_t elements = 0U;
    size_t planes = 0U;
    const int32_t code = rm_algebras_two_term_zero_divisor_count(count_of(args[0]), &elements, &planes, detail);
    res[0] = mxCreateDoubleMatrix(2, 1, mxREAL);
    mxGetPr(res[0])[0] = (double)elements;
    mxGetPr(res[0])[1] = (double)planes;
    return code;
}

/* The planes [i, j] as the rows of a count by 2 matrix. */
static int32_t h_two_term_planes(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    const size_t levels = count_of(args[0]);
    size_t elements = 0U;
    size_t planes = 0U;
    int32_t code = rm_algebras_two_term_zero_divisor_count(levels, &elements, &planes, detail);
    if (code != 0) {
        return code;
    }
    uint8_t *pairs = mxCalloc((2U * planes) + 2U, sizeof(uint8_t));
    size_t total = 0U;
    code = rm_algebras_two_term_zero_divisor_planes(levels, pairs, planes, &total, detail);
    res[0] = mxCreateDoubleMatrix((mwSize)planes, 2, mxREAL);
    double *out = mxGetPr(res[0]);
    for (size_t k = 0; k < planes; ++k) {
        out[k] = (double)pairs[2U * k];
        out[planes + k] = (double)pairs[(2U * k) + 1U];
    }
    return code;
}

static int32_t h_annihilator_angles(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[4] = {0.0};
    const int32_t code =
        rm_algebras_annihilator_angles(floats_in(args[0], 16U), 16U, floats_in(args[1], 16U), 16U, out, 4U, detail);
    res[0] = floats_out(out, 4U, 1U);
    return code;
}

static int32_t h_zero_divisor_from_octonions(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[16] = {0.0};
    const int32_t code =
        rm_algebras_zero_divisor_from_octonions(floats_in(args[0], 7U), 7U, floats_in(args[1], 7U), 7U, out, 16U, detail);
    res[0] = floats_out(out, 16U, 1U);
    return code;
}

/* ---- octonion symmetries ---- */

static double *f64_matrix_in(const mxArray *arr)
{
    double *rows = mxCalloc(RM_M8, sizeof(double));
    f64_rows(floats_in(arr, RM_M8), rows);
    return rows;
}

static int64_t *i64_matrix_in(const mxArray *arr)
{
    int64_t *rows = mxCalloc(RM_M8, sizeof(int64_t));
    i64_rows(ints_in(arr, RM_M8), rows);
    return rows;
}

static int32_t h_derivation_matrix(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[RM_M8] = {0.0};
    const int32_t code = rm_algebras_derivation_matrix(floats_in(args[0], 8U), floats_in(args[1], 8U), out, detail);
    res[0] = f64_matrix_out(out);
    return code;
}

static int32_t h_derivation_matrix_i64(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[RM_M8] = {0};
    const int32_t code = rm_algebras_derivation_matrix_i64(ints_in(args[0], 8U), ints_in(args[1], 8U), out, detail);
    res[0] = i64_matrix_out(out);
    return code;
}

static int32_t h_is_derivation(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_derivation(f64_matrix_in(args[0]), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_is_derivation_i64(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_derivation_i64(i64_matrix_in(args[0]), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_is_automorphism(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_automorphism(f64_matrix_in(args[0]), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_is_automorphism_i64(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_is_automorphism_i64(i64_matrix_in(args[0]), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_derivation_basis(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    (void)args;
    double *out = mxCalloc((size_t)14U * RM_M8, sizeof(double));
    const int32_t code = rm_algebras_derivation_basis(out, detail);
    res[0] = stack_out(out, 14U);
    return code;
}

static int32_t h_derivation_basis_i64(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    (void)args;
    int64_t *out = mxCalloc((size_t)14U * RM_M8, sizeof(int64_t));
    const int32_t code = rm_algebras_derivation_basis_i64(out, detail);
    res[0] = stack_i64_out(out, 14U);
    return code;
}

static int32_t h_automorphism_from_triple(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[RM_M8] = {0.0};
    const int32_t code = rm_algebras_automorphism_from_triple(floats_in(args[0], 24U), out, detail);
    res[0] = f64_matrix_out(out);
    return code;
}

static int32_t h_automorphism_from_triple_i64(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t out[RM_M8] = {0};
    const int32_t code = rm_algebras_automorphism_from_triple_i64(ints_in(args[0], 24U), out, detail);
    res[0] = i64_matrix_out(out);
    return code;
}

static int32_t h_automorphism_from_triple_float(const mxArray *const args[], mxArray *res[],
                                                RmAlgebrasErrorDetail *detail)
{
    double out[RM_M8] = {0.0};
    const int32_t code =
        rm_algebras_automorphism_from_triple_float(floats_in(args[0], 24U), real_scalar(args[1]), out, detail);
    res[0] = f64_matrix_out(out);
    return code;
}

static int32_t h_triality_matrices(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double *out = mxCalloc((size_t)3U * RM_M8, sizeof(double));
    const int32_t code = rm_algebras_triality_matrices(floats_in(args[0], 8U), out, detail);
    res[0] = stack_out(out, 3U);
    return code;
}

static int32_t h_triality_matrices_i64(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int64_t *out = mxCalloc((size_t)3U * RM_M8, sizeof(int64_t));
    const int32_t code = rm_algebras_triality_matrices_i64(ints_in(args[0], 8U), out, detail);
    res[0] = stack_i64_out(out, 3U);
    return code;
}

static int32_t h_triality_identity_holds(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_triality_identity_holds(floats_in(args[0], 8U), floats_in(args[1], 8U),
                                                             floats_in(args[2], 8U), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_triality_identity_holds_i64(const mxArray *const args[], mxArray *res[],
                                             RmAlgebrasErrorDetail *detail)
{
    int32_t flag = 0;
    const int32_t code = rm_algebras_triality_identity_holds_i64(ints_in(args[0], 8U), ints_in(args[1], 8U),
                                                                 ints_in(args[2], 8U), &flag, detail);
    res[0] = flag_out(flag);
    return code;
}

static int32_t h_derivation_defect(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out = 0.0;
    const int32_t code = rm_algebras_derivation_defect(f64_matrix_in(args[0]), &out, detail);
    res[0] = mxCreateDoubleScalar(out);
    return code;
}

static int32_t h_automorphism_defect(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out = 0.0;
    const int32_t code = rm_algebras_automorphism_defect(f64_matrix_in(args[0]), &out, detail);
    res[0] = mxCreateDoubleScalar(out);
    return code;
}

static int32_t h_exp_derivation(const mxArray *const args[], mxArray *res[], RmAlgebrasErrorDetail *detail)
{
    double out[RM_M8] = {0.0};
    double defect = 0.0;
    const int32_t code = rm_algebras_exp_derivation(f64_matrix_in(args[0]), out, &defect, detail);
    res[0] = f64_matrix_out(out);
    res[1] = mxCreateDoubleScalar(defect);
    return code;
}

static const RmOctEntry oct_table[] = {
    {"is_hurwitz", 1U, 1, h_is_hurwitz},
    {"is_integral_octonion", 2U, 1, h_is_integral_octonion},
    {"hurwitz_mul", 2U, 1, h_hurwitz_mul},
    {"hurwitz_norm", 1U, 1, h_hurwitz_norm},
    {"integral_octonion_mul", 3U, 1, h_integral_octonion_mul},
    {"octonion_norm", 2U, 1, h_octonion_norm},
    {"hurwitz_count", 1U, 1, h_hurwitz_count},
    {"octonion_count", 1U, 1, h_octonion_count},
    {"hurwitz_unit", 1U, 1, h_hurwitz_unit},
    {"octonion_unit", 2U, 1, h_octonion_unit},
    {"hurwitz_nearest", 1U, 1, h_hurwitz_nearest},
    {"hurwitz_nearest_exact", 2U, 1, h_hurwitz_nearest_exact},
    {"octonion_nearest", 2U, 1, h_octonion_nearest},
    {"octonion_nearest_exact", 3U, 1, h_octonion_nearest_exact},
    {"hurwitz_div_rem_right", 2U, 2, h_hurwitz_div_rem_right},
    {"hurwitz_div_rem_left", 2U, 2, h_hurwitz_div_rem_left},
    {"octonion_div_rem_right", 3U, 2, h_octonion_div_rem_right},
    {"octonion_div_rem_left", 3U, 2, h_octonion_div_rem_left},
    {"zero_divisor_work_len", 1U, 1, h_zero_divisor_work_len},
    {"is_zero_divisor_in", 3U, 1, h_is_zero_divisor_in},
    {"is_zero_divisor_float_in", 3U, 1, h_is_zero_divisor_float_in},
    {"annihilator_in", 3U, 1, h_annihilator_in},
    {"annihilator_float_in", 3U, 1, h_annihilator_float_in},
    {"two_term_zero_divisor_count", 1U, 1, h_two_term_count},
    {"two_term_zero_divisor_planes", 1U, 1, h_two_term_planes},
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
};

#define RM_OCT_LEN (sizeof oct_table / sizeof oct_table[0])

static void list_functions(mxArray *plhs[])
{
    plhs[0] = mxCreateCellMatrix(1, RM_OCT_LEN);
    for (size_t i = 0; i < RM_OCT_LEN; ++i) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(oct_table[i].name));
    }
}

static void run_entry(const RmOctEntry *ent, int nrhs, const mxArray *prhs[], int nlhs, mxArray *plhs[])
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
        fail("invalid_input", "usage: ricemath_algebras_octonion_mex(name, inputs...)");
        return;
    }
    if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
        return;
    }
    for (size_t i = 0; i < RM_OCT_LEN; ++i) {
        if (strcmp(oct_table[i].name, name) == 0) {
            run_entry(&oct_table[i], nrhs, prhs, nlhs, plhs);
            return;
        }
    }
    fail("invalid_input", "unknown function name");
}
