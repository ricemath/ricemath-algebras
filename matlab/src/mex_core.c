/* MEX gateway of ricemath.algebras over the C library. One translation unit.
 * Call: ricemath_algebras_mex('version'), ('functions') or (name, arg1, ...).
 * Every argument is a real double array; an argument of size k > 1 holds one element per
 * column (first dimension k); the arguments broadcast; the result keeps the input shape. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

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

#include "ricemath_algebras_mex_table.h"

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);

static void fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, RM_ID_PREFIX "%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static void fail_code(int32_t code, const RmAlgebrasErrorDetail *detail)
{
    char text[200];
    (void)snprintf(text, sizeof text, "%s%s%s", detail->field, detail->field[0] != '\0' ? ": " : "",
                   detail->reason);
    fail(rm_algebras_error_kind_name(code), text);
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
    if (size > 1U && ((size_t)mxGetM(arr) != size || (size_t)mxGetNumberOfElements(arr) % size != 0U)) {
        fail("invalid_input", "an input has the wrong first dimension");
        return 0;
    }
    return (size_t)mxGetNumberOfElements(arr) / size;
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

static void run(const RmEntry *ent, const mxArray *const args[], mxArray *plhs[])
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
            fail_code(code, &detail);
        }
    }
}

static void list_functions(mxArray *plhs[])
{
    plhs[0] = mxCreateCellMatrix(1, RM_TABLE_LEN);
    for (size_t i = 0; i < RM_TABLE_LEN; ++i) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "usage: ricemath_algebras_mex(name, inputs...)");
        return;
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
        if (ent == NULL) {
            fail("invalid_input", "unknown function name");
        } else if ((size_t)nrhs - 1U != ent->nargs) {
            fail("invalid_input", "wrong number of inputs");
        } else {
            run(ent, &prhs[1], plhs);
        }
    }
}
