/* Five modules and one caller-owned error detail, using the C99 interface. */
#include "ricemath_algebras.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    const int8_t sig[] = {-1};
    const double a[] = {3.0, 4.0};
    const double x[] = {4.0, 1.0};
    const double zero[] = {0.0, 0.0};
    double out[2] = {0.0, 0.0};
    double norm = 0.0;
    RmAlgebrasErrorDetail detail = {0};
    int32_t code = 0;

    if (rm_algebras_cd_norm(sig, 1, a, 2, &norm, NULL) != RM_ALGEBRAS_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("norm: %.15g\n", norm);
    if (rm_algebras_division_inverse(sig, 1, a, 2, out, 2, NULL) != RM_ALGEBRAS_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("inverse: %.15g %.15g\n", out[0], out[1]);
    if (rm_algebras_dual_sqrt(x, 2, out, 2, NULL) != RM_ALGEBRAS_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("dual sqrt: %.15g %.15g\n", out[0], out[1]);
    if (rm_algebras_to_null_basis(a, out, NULL) != RM_ALGEBRAS_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("null basis: %.15g %.15g\n", out[0], out[1]);
    if (rm_algebras_exp(sig, 1, zero, 2, out, 2, NULL) != RM_ALGEBRAS_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("exp: %.15g %.15g\n", out[0], out[1]);
    code = rm_algebras_dual_sqrt(x, 1, out, 2, &detail);
    if (code != RM_ALGEBRAS_INVALID_INPUT + 256) {
        return EXIT_FAILURE;
    }
    (void)printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
                 " field=%s reason=%s\n", code, rm_algebras_error_kind(code),
                 rm_algebras_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return EXIT_SUCCESS;
}
