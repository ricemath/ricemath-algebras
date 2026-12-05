/* MEX gateway of ricemath.algebras over the C library. One translation unit.
 * Call: ricemath_algebras_mex('version'), ('functions') or (name, arg1, ...).
 * Every argument is a real double array; an argument of size k > 1 holds one element per
 * column (first dimension k); the arguments broadcast; the result keeps the input shape. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include <math.h>

#include <mex.h>

#include "ricemath_algebras.h"

#define RM_MAX_ARGS 4U
#define RM_MAX_IN 16U
#define RM_MAX_DIMS 8U
#define RM_ID_PREFIX "ricemath:algebras:"

typedef int32_t (*RmShim)(const double *in, double *out, RmAlgebrasErrorDetail *detail);

typedef struct RmEntry {
    const char *name;
    size_t nargs;
    size_t arg_size[RM_MAX_ARGS];
    size_t out_size;
    RmShim call;
} RmEntry;

#define RM_MAX_SIG 6U
#define RM_MAX_VEC 3U
#define RM_ZD_START 64U
#define RM_OUT_ELEM 0
#define RM_OUT_MAT 1
#define RM_OUT_ONE 2
#define RM_OUT_PAIR 3
#define RM_OUT_ZD 4

/* Slice call: a signature, up to three real vectors and up to two scalars (indices too). */
typedef struct RmSliceIn {
    const int8_t *sig;
    size_t sig_len;
    const double *v[RM_MAX_VEC];
    size_t v_len[RM_MAX_VEC];
    double s[2];
} RmSliceIn;
typedef struct RmSliceOut {
    double *out;
    int8_t (*zd)[6];
    size_t cap;
    size_t count;
} RmSliceOut;
typedef int32_t (*RmSliceShim)(const RmSliceIn *in, RmSliceOut *res, RmAlgebrasErrorDetail *detail);
typedef struct RmSliceEntry {
    const char *name;
    const char *kinds;
    int out_kind;
    RmSliceShim call;
} RmSliceEntry;

#include "ricemath_algebras_mex_table.h"

static void fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, RM_ID_PREFIX "%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static void fail_code(int32_t code, const RmAlgebrasErrorDetail *detail,
                      int nlhs, mxArray *plhs[])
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
    mxDestroyArray(plhs[0]);
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    mxDestroyArray(plhs[1]);
    plhs[1] = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(plhs[1], 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(plhs[1], 0, "kind_name", mxCreateString(kind));
    mxSetField(plhs[1], 0, "message", mxCreateString(text));
    mxSetField(plhs[1], 0, "field", mxCreateString(detail->field));
    mxSetField(plhs[1], 0, "reason", mxCreateString(detail->reason));
    mxSetField(plhs[1], 0, "set", mxCreateDoubleScalar((double)detail->set));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const double values[] = {(double)detail->expected, (double)detail->found, (double)detail->index,
                             detail->expected_value, detail->found_value};
    for (unsigned int k = 0; k < 5U; ++k) {
        if ((detail->set & (1U << k)) != 0U) {
            (void)mxAddField(plhs[1], numbers[k]);
            mxSetField(plhs[1], 0, numbers[k], mxCreateDoubleScalar(values[k]));
        }
    }
}

static const RmEntry *find_entry(const char *name)
{
    for (size_t i = 0; i < RM_TABLE_LEN; ++i) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

static size_t arg_count(const mxArray *arr, size_t size)
{
    if (!mxIsDouble(arr) || mxIsComplex(arr) || mxIsSparse(arr)) {
        fail("invalid_input", "every input must be a real full double array");
        return 0;
    }
    if (size > 1U && (mxGetM(arr) != size || mxGetNumberOfElements(arr) % size != 0U)) {
        fail("invalid_input", "an input has the wrong first dimension");
        return 0;
    }
    return mxGetNumberOfElements(arr) / size;
}

/* Count the elements of every argument; return n, the broadcast count, and the driver index. */
static size_t broadcast(const RmEntry *ent, const mxArray *const args[], size_t counts[], size_t *driver)
{
    size_t total = 1U;
    *driver = 0U;
    for (size_t a = 0; a < ent->nargs; ++a) {
        counts[a] = arg_count(args[a], ent->arg_size[a]);
        if (counts[a] != 1U && total == 1U) {
            total = counts[a];
            *driver = a;
        }
    }
    for (size_t a = 0; a < ent->nargs; ++a) {
        if (counts[a] != 1U && counts[a] != total) {
            fail("invalid_input", "the inputs have sizes that do not broadcast");
        }
    }
    return total;
}

static mxArray *make_output(const mxArray *driver, size_t driver_size, size_t out_size)
{
    mwSize od[RM_MAX_DIMS + 1U];
    const mwSize nd = mxGetNumberOfDimensions(driver);
    const mwSize *dd = mxGetDimensions(driver);
    if (nd > RM_MAX_DIMS) {
        fail("invalid_input", "an input has too many dimensions");
        return NULL;
    }
    mwSize out_nd = nd;
    for (mwSize d = 0; d < nd; ++d) {
        od[d] = dd[d];
    }
    if (driver_size > 1U || (out_size > 1U && dd[0] == 1U)) {
        od[0] = (mwSize)out_size;
    } else if (out_size > 1U) {
        for (mwSize d = nd; d > 0U; --d) {
            od[d] = dd[d - 1U];
        }
        od[0] = (mwSize)out_size;
        out_nd = nd + 1U;
    }
    return mxCreateNumericArray(out_nd, od, mxDOUBLE_CLASS, mxREAL);
}

static void run(const RmEntry *ent, const mxArray *const args[], int nlhs, mxArray *plhs[])
{
    size_t counts[RM_MAX_ARGS];
    size_t driver = 0U;
    const size_t n = broadcast(ent, args, counts, &driver);
    plhs[0] = make_output(args[driver], ent->arg_size[driver], ent->out_size);
    double *out = mxGetPr(plhs[0]);
    for (size_t e = 0; e < n; ++e) {
        double in[RM_MAX_IN];
        size_t pos = 0U;
        for (size_t a = 0; a < ent->nargs; ++a) {
            const size_t size = ent->arg_size[a];
            const double *src = mxGetPr(args[a]);
            (void)memcpy(&in[pos], &src[(counts[a] == 1U ? 0U : e) * size], size * sizeof(double));
            pos += size;
        }
        RmAlgebrasErrorDetail detail;
        (void)memset(&detail, 0, sizeof detail);
        const int32_t code = ent->call(in, &out[e * ent->out_size], &detail);
        if (code != 0) {
            fail_code(code, &detail, nlhs, plhs);
            return;
        }
    }
}

static const RmSliceEntry *find_slice(const char *name)
{
    for (size_t i = 0; i < RM_SLICE_LEN; ++i) {
        if (strcmp(rm_slice_table[i].name, name) == 0) {
            return &rm_slice_table[i];
        }
    }
    return NULL;
}

/* A slice argument is a real full double vector; an empty one gets a valid pointer. */
static const double *slice_data(const mxArray *arr, size_t *len)
{
    static const double none[1] = {0.0};
    if (!mxIsDouble(arr) || mxIsComplex(arr) || mxIsSparse(arr) || mxGetNumberOfDimensions(arr) != 2U ||
        (mxGetM(arr) > 1U && mxGetN(arr) > 1U)) {
        fail("invalid_input", "a slice input must be a real vector");
        return none;
    }
    *len = mxGetNumberOfElements(arr);
    return *len == 0U ? none : mxGetPr(arr);
}

static double scalar_value(const mxArray *arr, char kind)
{
    size_t len = 0U;
    const double *data = slice_data(arr, &len);
    const double value = len == 1U ? data[0] : -1.0;
    if (len != 1U || !isfinite(value) || (kind == 'i' && (value < 0.0 || value > 1.0e9 || value != floor(value)))) {
        fail("invalid_input", "a scalar input must be one finite number (an index: a whole number)");
    }
    return value;
}

static void read_sig(const mxArray *arr, int8_t sig[RM_MAX_SIG], RmSliceIn *in)
{
    size_t len = 0U;
    const double *data = slice_data(arr, &len);
    if (len > RM_MAX_SIG) {
        fail("invalid_input", "a signature has at most six gammas");
        return;
    }
    for (size_t k = 0; k < len; ++k) {
        if (data[k] != -1.0 && data[k] != 0.0 && data[k] != 1.0) {
            fail("invalid_input", "a gamma must be -1, 0 or 1");
            return;
        }
        sig[k] = (int8_t)data[k];
    }
    in->sig = sig;
    in->sig_len = len;
}

static void read_slice_args(const RmSliceEntry *ent, const mxArray *const args[], int8_t sig[RM_MAX_SIG],
                            RmSliceIn *in)
{
    size_t nvec = 0U;
    size_t nsca = 0U;
    read_sig(args[0], sig, in);
    for (size_t k = 0; ent->kinds[k] != '\0'; ++k) {
        if (ent->kinds[k] == 'v') {
            in->v[nvec] = slice_data(args[k + 1U], &in->v_len[nvec]);
            nvec += 1U;
        } else {
            in->s[nsca] = scalar_value(args[k + 1U], ent->kinds[k]);
            ++nsca;
        }
    }
}

/* The writable length of a double output buffer, by the length rule of docs/c-api.md. */
static size_t buffer_len(int kind, size_t sig_len)
{
    const size_t dim = (size_t)1U << sig_len;
    if (kind == RM_OUT_ELEM) {
        return dim;
    }
    if (kind == RM_OUT_MAT) {
        return dim * dim;
    }
    return kind == RM_OUT_PAIR ? 2U : 1U;
}

/* Two-term zero divisors: a caller buffer that grows once from the count the C library reports. */
static void run_zero_divisors(const RmSliceEntry *ent, const RmSliceIn *in, int nlhs, mxArray *plhs[])
{
    RmAlgebrasErrorDetail detail;
    RmSliceOut res = {NULL, NULL, RM_ZD_START, 0U};
    (void)memset(&detail, 0, sizeof detail);
    res.zd = mxCalloc(res.cap, 6U);
    int32_t code = ent->call(in, &res, &detail);
    if (code == 0 && res.count > res.cap) {
        mxFree(res.zd);
        res.cap = res.count;
        res.zd = mxCalloc(res.cap, 6U);
        code = ent->call(in, &res, &detail);
    }
    if (code != 0) {
        mxFree(res.zd);
        fail_code(code, &detail, nlhs, plhs);
            return;
        return;
    }
    plhs[0] = mxCreateDoubleMatrix((mwSize)(res.count * 6U), 1, mxREAL);
    double *out = mxGetPr(plhs[0]);
    for (size_t e = 0; e < res.count; ++e) {
        for (size_t c = 0; c < 6U; ++c) {
            out[e * 6U + c] = (double)res.zd[e][c];
        }
    }
    mxFree(res.zd);
}

static void run_slice(const RmSliceEntry *ent, const mxArray *const args[], int nlhs, mxArray *plhs[])
{
    int8_t sig[RM_MAX_SIG] = {0};
    RmSliceIn in;
    (void)memset(&in, 0, sizeof in);
    read_slice_args(ent, args, sig, &in);
    if (ent->out_kind == RM_OUT_ZD) {
        run_zero_divisors(ent, &in, nlhs, plhs);
        return;
    }
    RmSliceOut res = {NULL, NULL, buffer_len(ent->out_kind, in.sig_len), 0U};
    plhs[0] = mxCreateDoubleMatrix((mwSize)(ent->out_kind == RM_OUT_ONE ? 1U : res.cap), 1, mxREAL);
    res.out = mxGetPr(plhs[0]);
    RmAlgebrasErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t code = ent->call(&in, &res, &detail);
    if (code != 0) {
        fail_code(code, &detail, nlhs, plhs);
            return;
    }
}

static void list_functions(mxArray *plhs[])
{
    plhs[0] = mxCreateCellMatrix(1, RM_TABLE_LEN + RM_SLICE_LEN);
    for (size_t i = 0; i < RM_TABLE_LEN; ++i) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    for (size_t i = 0; i < RM_SLICE_LEN; ++i) {
        mxSetCell(plhs[0], (mwIndex)(RM_TABLE_LEN + i), mxCreateString(rm_slice_table[i].name));
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "usage: ricemath_algebras_mex(name, inputs...)");
        return;
    }
    if (nlhs > 1) {
        plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if ((strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) && nrhs != 1) {
        fail("invalid_input", "utility commands take no inputs");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_algebras_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
    } else {
        const RmEntry *ent = find_entry(name);
        const RmSliceEntry *sl = find_slice(name);
        if (sl != NULL) {
            if ((size_t)nrhs != strlen(sl->kinds) + 2U) {
                fail("invalid_input", "wrong number of inputs");
            } else {
                run_slice(sl, &prhs[1], nlhs, plhs);
            }
        } else if (ent == NULL) {
            fail("invalid_input", "unknown function name");
        } else if ((size_t)nrhs - 1U != ent->nargs) {
            fail("invalid_input", "wrong number of inputs");
        } else {
            run(ent, &prhs[1], nlhs, plhs);
        }
    }
}
