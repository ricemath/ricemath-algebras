/* Own interface declarations from the public reference in PROVENANCE.md.
 * 64-bit Windows only; no Microsoft SDK header is used.
 */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error "The XLL requires 64-bit Windows"
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err, w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The single-reference variant holds a 4-byte count and a 16-byte grid
 * rectangle (20 bytes). The union rounds to 24 for 8-byte pointer alignment;
 * xltype follows at 24, and the complete object rounds from 28 to 32. */
_Static_assert(sizeof(void *) == 8 && sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
#define TYPE_basis "QQBB$"
#define TYPE_dual "QQ$"
#define TYPE_rot "QQQ$"
#define TYPE_qmat "QQ$"
#define TYPE_axang "QQB$"
#define TYPE_qpair "QQQ$"
#define TYPE_slerp "QQQB$"
#define TYPE_ivmul "QQQQ$"
#define TYPE_ivinv "QQQ$"
#define TYPE_ivnorm "QQQ$"
#define TYPE_bigone "QQ$"
#define TYPE_bigtwo "QQQ$"
#define TYPE_fast4 "QQQ$"
#define TYPE_fast8 "QQQ$"
#define TYPE_div2 "QQQQ$"
#define TYPE_div3 "QQQQQ$"
#define TYPE_tprod "QBBB$"
#define TYPE_lwork "QB$"
#define TYPE_lcnt "QQ$"
#define TYPE_lmul "QQQQ$"
#define TYPE_lmuld "QQQQ$"
#define TYPE_lconj "QQQ$"
#define TYPE_lnorm "QQQ$"
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
