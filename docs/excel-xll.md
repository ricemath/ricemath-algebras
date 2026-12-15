# Excel XLL add-in

## Status

The XLL is a 64-bit Excel for Windows add-in. It is not signed and not published. It is a thin binding of the C library (see [c-api.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md)); every number is made by the C functions. 32-bit Excel is not supported.

## Which route

Two routes give the same functions under the same names `ALGEBRAS.<ID>`:

- The Office.js add-in ([excel.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md)) works where Office.js exists: Excel on the web, on the Mac and on Windows.
- The XLL works in Windows desktop Excel only. It needs no web server and is faster on large sheets.

Load only one of the two. Both register the same names, so a second one makes the names clash.

## Functions

Each UDF takes cell ranges (one row or one column) and numbers, and returns a row. An enum number is a plain number: signature entries are -1, 0 or 1, the split-quaternion kind is 1 (elliptic), 0 (parabolic) or -1 (hyperbolic); predicates give 0 or 1. Angles are in radians; all values are dimensionless.

| Excel name | Arguments | Result | C function |
| --- | --- | --- | --- |
| `ALGEBRAS.BASIS_PRODUCT` | signature row (-1, 0 or 1 each), index i, index j (0 to 63) | row [sign, index] | `rm_algebras_basis_product` |
| `ALGEBRAS.DUAL_SIN` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_sin` |
| `ALGEBRAS.DUAL_COS` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_cos` |
| `ALGEBRAS.DUAL_TAN` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_tan` |
| `ALGEBRAS.DUAL_SINH` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_sinh` |
| `ALGEBRAS.DUAL_COSH` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_cosh` |
| `ALGEBRAS.DUAL_TANH` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_tanh` |
| `ALGEBRAS.DUAL_ATAN` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_atan` |
| `ALGEBRAS.DUAL_SQRT` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_sqrt` |
| `ALGEBRAS.DUAL_ASIN` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_asin` |
| `ALGEBRAS.DUAL_ACOS` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_acos` |
| `ALGEBRAS.DUAL_ASINH` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_asinh` |
| `ALGEBRAS.DUAL_ACOSH` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_acosh` |
| `ALGEBRAS.DUAL_ATANH` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_atanh` |
| `ALGEBRAS.DUAL_EXP_M1` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_exp_m1` |
| `ALGEBRAS.DUAL_LN_1P` | row [value, tangent seed] | row [value, derivative] | `rm_algebras_dual_ln_1p` |
| `ALGEBRAS.DUAL_POWF` | row [value, tangent seed], real exponent | row [value, derivative] | `rm_algebras_dual_powf` |
| `ALGEBRAS.EXP` | signature row, element coefficient row | coefficient row | `rm_algebras_exp` |
| `ALGEBRAS.LN` | signature row, element coefficient row | coefficient row | `rm_algebras_ln` |
| `ALGEBRAS.SIN` | signature row, element coefficient row | coefficient row | `rm_algebras_sin` |
| `ALGEBRAS.COS` | signature row, element coefficient row | coefficient row | `rm_algebras_cos` |
| `ALGEBRAS.SINH` | signature row, element coefficient row | coefficient row | `rm_algebras_sinh` |
| `ALGEBRAS.COSH` | signature row, element coefficient row | coefficient row | `rm_algebras_cosh` |
| `ALGEBRAS.POWF` | signature row, element coefficient row, real exponent | coefficient row | `rm_algebras_powf` |
| `ALGEBRAS.LEFT_MUL_MATRIX` | signature row, element coefficient row | row-major matrix, flattened to one row | `rm_algebras_left_mul_matrix` |
| `ALGEBRAS.RIGHT_MUL_MATRIX` | signature row, element coefficient row | row-major matrix, flattened to one row | `rm_algebras_right_mul_matrix` |
| `ALGEBRAS.CROSS7` | two rows of seven coefficients | row of seven coefficients | `rm_algebras_cross7` |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISORS` | signature row, capacity 0 to 682 | row [total, i, j, s, k, l, t, ...] | `rm_algebras_two_term_zero_divisors` |
| `ALGEBRAS.IS_ZERO_DIVISOR_PAIR` | signature row, two element rows | number 0 or 1 | `rm_algebras_is_zero_divisor_pair` |
| `ALGEBRAS.IS_COMMUTATIVE` | signature row | number 0 or 1 | `rm_algebras_is_commutative` |
| `ALGEBRAS.IS_ASSOCIATIVE` | signature row | number 0 or 1 | `rm_algebras_is_associative` |
| `ALGEBRAS.IS_ALTERNATIVE` | signature row | number 0 or 1 | `rm_algebras_is_alternative` |
| `ALGEBRAS.IS_FLEXIBLE` | signature row | number 0 or 1 | `rm_algebras_is_flexible` |
| `ALGEBRAS.IS_COMPOSITION` | signature row | number 0 or 1 | `rm_algebras_is_composition` |
| `ALGEBRAS.SPLIT_POLAR` | row of two coefficients | row of two coefficients | `rm_algebras_split_polar` |
| `ALGEBRAS.TO_NULL_BASIS` | row of two coefficients | row of two coefficients | `rm_algebras_to_null_basis` |
| `ALGEBRAS.FROM_NULL_BASIS` | row of two coefficients | row of two coefficients | `rm_algebras_from_null_basis` |
| `ALGEBRAS.SPLIT_SQRT` | row of two coefficients | row of two coefficients | `rm_algebras_split_sqrt` |
| `ALGEBRAS.SPLIT_SIN` | row of two coefficients | row of two coefficients | `rm_algebras_split_sin` |
| `ALGEBRAS.SPLIT_COS` | row of two coefficients | row of two coefficients | `rm_algebras_split_cos` |
| `ALGEBRAS.SPLIT_QUATERNION_TO_MATRIX` | row of four coefficients | row of four coefficients | `rm_algebras_split_quaternion_to_matrix` |
| `ALGEBRAS.SPLIT_QUATERNION_FROM_MATRIX` | row of four coefficients | row of four coefficients | `rm_algebras_split_quaternion_from_matrix` |
| `ALGEBRAS.SPLIT_QUATERNION_KIND` | row of four coefficients | number -1, 0 or 1 | `rm_algebras_split_quaternion_kind` |
| `ALGEBRAS.SPLIT_FROM_POLAR` | radius rho, hyperbolic angle phi | row of two coefficients | `rm_algebras_split_from_polar` |

## Errors

The XLL returns an Excel error value, never a crash. `#NUM!` means the input is invalid or the function has no value for it (a pole, a zero divisor, a range of the wrong size, a text cell, a number that is not finite). `#VALUE!` means the C library reported another kind of error (see [c-api.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md)).

## Build

The gate builds the XLL with the commands in `tools/gate.sh`: the C library for the Rust target `x86_64-pc-windows-gnu`, then mingw-w64 `x86_64-w64-mingw32-gcc` with `-shared`. The output is `target/xll/ricemath_algebras.xll`. The build has no signing step and no certificate placeholder.

## Install and unblock

These are owner steps. The gate does not run them.

1. Copy `ricemath_algebras.xll` to a trusted folder (a folder that you add to Excel's trusted locations).
2. The XLL is never code-signed (owner decision D55). If the file came from a download, right-click it, choose Properties, tick Unblock and click OK. Do this before you add it.
3. In Excel choose File > Options > Add-ins. At Manage choose Excel Add-ins, click Go, click Browse and pick the file.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Check that the file is the one you built, then allow it.

To remove it, clear the add-in in the same dialog.

## The declarations

The XLL needs the Excel C API types (XLOPER12 and the callback). The file `excel-xll/src/xll_abi.h` holds own declarations written from the public Excel C API reference (see `PROVENANCE.md`). No Microsoft SDK file is in the tree, and none is fetched. Static assertions pin the size (32 bytes) and the tag offset (24) of XLOPER12, so a wrong layout fails the build. The public reference pages are licensed CC BY 4.0; the declarations copy no text and no code from them.

## Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
- `clang-tidy` with `excel-xll/.clang-tidy`, and `cppcheck --platform=win64`.
- The harness `target/xll/harness.exe` runs under wine. It loads the XLL, checks every registration, calls each UDF, replays the fixture rows bit by bit and checks this document.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask to install Mono or Gecko.
- The exception syntax: under wine the harness uses the `x86_64-w64-mingw32` structured-exception (SEH) model; the XLL uses no C++ exceptions, and a C-library error becomes an Excel error value inside the UDF.

The harness keeps this document equal to the XLL: it requires every Excel name of the table above to occur in the text, and it compares the example below line by line.

## Example

The harness calls three UDFs of different modules (dual, exp_log and split_complex) and one `#NUM!` case (the square root of a negative dual value), and prints 12 significant digits. The block must equal the output.

<!-- expected output of the XLL harness example -->
```text
=ALGEBRAS.DUAL_SIN({0.5, 2}) = 0.479425538604, 1.75516512378
=ALGEBRAS.EXP({-1}, {0.5, 1}) = 0.890807904293, 1.38735111133
=ALGEBRAS.SPLIT_POLAR({2, 0.5}) = 1.9364916731, 0.255412811883
=ALGEBRAS.DUAL_SQRT({-1, 1}) = #NUM!
```
