/* C99 test of the exact, big fraction, interval and fast product functions. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_algebras_exact.h"

static int fail(const char *what)
{
    printf("FAIL %s\n", what);
    return 1;
}

static int check_large(RmAlgebrasErrorDetail *dp)
{
    int bad = 0;
    /* Large-dimension product (N = 8, octonions). */
    const int8_t g[3] = {-1, -1, -1};
    const double a[8] = {1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    const double b[8] = {1.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    double o[8];
    double work[128];
    size_t wlen = 0;
    uint64_t cnt = 0;
    bad += rm_algebras_large_work_len(8, &wlen, dp) != 0 || wlen == 0 || wlen > 128 ? fail("large_work_len") : 0;
    bad += wlen > 128 || rm_algebras_mul_large(g, 3, a, 8, b, 8, o, 8, work, wlen, dp) != 0 || o[0] != 5.0 || o[1] != 0.0 ? fail("mul_large") : 0;
    bad += rm_algebras_large_multiplication_count(g, 3, &cnt, dp) != 0 || cnt != 58 ? fail("large_count") : 0;
    return bad;
}

static int check_bounds(RmAlgebrasErrorDetail *dp)
{
    int bad = 0;
    /* An interval bound over all bracketings of a quaternion norm. */
    {
        const int8_t sig[2] = {-1, -1};
        const RmAlgebrasInterval a[4] = {{1.0, 2.0}, {1.0, 2.0}, {1.0, 2.0}, {1.0, 2.0}};
        RmAlgebrasInterval n = {0.0, 0.0};
        bad += rm_algebras_interval_norm(sig, 2, a, 4, &n, dp) != 0 || n.lo > 4.0 || n.hi < 16.0 ? fail("interval_norm") : 0;
    }

    /* A fast product agrees with the exact one. */
    {
        const double p[4] = {1.0, 1.0, 0.0, 0.0};
        const double q[4] = {1.0, -1.0, 0.0, 0.0};
        double o[4];
        bad += rm_algebras_quaternion_mul(p, 4, q, 4, o, 4, dp) != 0 || o[0] != 2.0 || o[1] != 0.0 ? fail("fast") : 0;
    }
    return bad;
}

static int check_exact(RmAlgebrasErrorDetail *dp)
{
    int bad = 0;
    /* Exact quaternion product (1 + i)(1 - i) = 2. */
    {
        const int8_t sig[2] = {-1, -1};
        const RmAlgebrasRatio a[4] = {{1, 1}, {1, 1}, {0, 1}, {0, 1}};
        const RmAlgebrasRatio b[4] = {{1, 1}, {-1, 1}, {0, 1}, {0, 1}};
        RmAlgebrasRatio o[4];
        bad += rm_algebras_exact_mul(sig, 2, a, 4, b, 4, o, 4, dp) != 0 || o[0].num != 2 || o[1].num != 0 ? fail("exact_mul") : 0;
    }

    /* A big fraction in text and the needed size. */
    {
        char buf[16];
        char tiny[2];
        size_t needed = 0;
        bad += rm_algebras_big_ratio_quotient("1", "3/9", buf, sizeof buf, &needed, dp) != 0 || needed != 4 || strcmp(buf, "3/1") != 0 ? fail("big") : 0;
        bad += rm_algebras_big_ratio_normalize("100000000000000000000/300000000000000000000", tiny, sizeof tiny, &needed, dp) != 0 || needed != 4 || tiny[0] != 0 ? fail("size") : 0;
    }
    return bad;
}

static int check_inverse(const RmAlgebrasRatio *x, RmAlgebrasRatio *r, RmAlgebrasErrorDetail *d)
{
    return rm_algebras_ratio_inverse(x, r, d) != 0 || r->num != -2 || r->den != 3 ? fail("inverse") : 0;
}

int main(void)
{
    int bad = 0;
    RmAlgebrasErrorDetail d;
    RmAlgebrasRatio x = {-6, 4};
    RmAlgebrasRatio r = {0, 1};

    /* An exact inverse: 1 / (-3/2) = -2/3. */
    bad += check_inverse(&x, &r, &d);
    x.num = 0;
    bad += (rm_algebras_ratio_inverse(&x, &r, &d) & 255) != RM_ALGEBRAS_NO_VALUE ? fail("zero") : 0;
    bad += (rm_algebras_ratio_inverse(NULL, &r, &d) & 255) != RM_ALGEBRAS_NULL_POINTER ? fail("null") : 0;

    bad += check_exact(&d);
    bad += check_bounds(&d);
    bad += check_large(&d);
    printf(bad == 0 ? "exact.c: ok\n" : "");
    return bad;
}
