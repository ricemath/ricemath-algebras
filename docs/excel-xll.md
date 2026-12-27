# Excel XLL add-in

## Install

The XLL is a 64-bit Excel for Windows add-in. It is not signed and not published. It is a thin binding of the C library (see [c-api.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md)); every number is made by the C functions. 32-bit Excel is not supported.

### Build

Build the XLL with the C library for the Rust target `x86_64-pc-windows-gnu`, then mingw-w64 `x86_64-w64-mingw32-gcc` with `-shared`. The output is `target/xll/ricemath_algebras.xll`. The build has no signing step and no certificate placeholder.

### Install and unblock

Do these steps by hand on your computer.

1. Copy `ricemath_algebras.xll` to a trusted folder (a folder that you add to Excel's trusted locations).
2. The XLL is never code-signed. If the file came from a download, right-click it, choose Properties, tick Unblock and click OK. Do this before you add it.
3. In Excel choose File > Options > Add-ins. At Manage choose Excel Add-ins, click Go, click Browse and pick the file.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Check that the file is the one you built, then allow it.

To remove it, clear the add-in in the same dialog.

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
| `ALGEBRAS.ROTATE` | quaternion row (w, x, y, z), vector row (x, y, z) in one unit | row of three numbers in the unit of the vector | `rm_algebras_rotate` |
| `ALGEBRAS.ROTATION_TO_MATRIX` | quaternion row (w, x, y, z) | row of nine numbers, the 3 by 3 matrix row by row, no unit | `rm_algebras_rotation_to_matrix` |
| `ALGEBRAS.FROM_AXIS_ANGLE` | axis row (x, y, z), angle in radian | row of four numbers, a unit quaternion, no unit | `rm_algebras_from_axis_angle` |
| `ALGEBRAS.ANGLE_BETWEEN` | two quaternion rows | number, the angle in radian | `rm_algebras_angle_between` |
| `ALGEBRAS.SLERP` | two quaternion rows, t (no unit) | row of four numbers, a quaternion | `rm_algebras_slerp` |
| `ALGEBRAS.INTERVAL_MUL` | signature row, two interval rows lo, hi, lo, hi, ... (unit u and v) | row of pairs lo, hi that holds the product of all points (unit u v) | `rm_algebras_interval_mul` |
| `ALGEBRAS.INTERVAL_INVERSE` | signature row, interval row (unit u) | row of pairs lo, hi (unit 1/u); #NUM! if the norm interval holds 0 | `rm_algebras_interval_inverse` |
| `ALGEBRAS.INTERVAL_NORM` | signature row, interval row (unit u) | one pair lo, hi (unit u squared) | `rm_algebras_interval_norm` |
| `ALGEBRAS.BIG_RATIO_NORMALIZE` | text p/q or p, any length | text in lowest terms | `rm_algebras_big_ratio_normalize` |
| `ALGEBRAS.DIV_RIGHT_U` | Signature gammas, then element rows a and b, each with one standard deviation per coefficient | row of a times the inverse of b, its standard deviations and a note `first order` | `rm_algebras_div_right_u` |
| `ALGEBRAS.DIV_LEFT_U` | as `DIV_RIGHT_U` | row of the inverse of b times a, its standard deviations and a note | `rm_algebras_div_left_u` |
| `ALGEBRAS.BIG_RATIO_QUOTIENT` | two texts p/q or p | text x/y exactly; #NUM! if y is 0 | `rm_algebras_big_ratio_quotient` |
| `ALGEBRAS.CD_CONJ` | signature row, element row | row of coefficients, the conjugate, same unit | `rm_algebras_cd_conj` |
| `ALGEBRAS.QUATERNION_MUL` | two quaternion rows (w, x, y, z) | row of four numbers, in the product of the units | `rm_algebras_quaternion_mul` |
| `ALGEBRAS.SPLIT_OCTONION_MUL` | two rows of eight coefficients | row of eight numbers, in the product of the units | `rm_algebras_split_octonion_mul` |
| `ALGEBRAS.DIVISION_COMMUTATOR` | signature row, two element rows | row of coefficients, a b - b a, no unit | `rm_algebras_division_commutator` |
| `ALGEBRAS.DIVISION_ASSOCIATOR` | signature row, three element rows | row of coefficients, (a b) c - a (b c), no unit | `rm_algebras_division_associator` |
| `ALGEBRAS.DIVISION_MOUFANG_LEFT` | signature row, three element rows x, y, z | row of coefficients, the left Moufang difference, no unit | `rm_algebras_division_moufang_left` |
| `ALGEBRAS.DIVISION_MOUFANG_MIDDLE` | signature row, three element rows x, y, z | row of coefficients, the middle Moufang difference, no unit | `rm_algebras_division_moufang_middle` |
| `ALGEBRAS.DIVISION_MOUFANG_RIGHT` | signature row, three element rows x, y, z | row of coefficients, the right Moufang difference, no unit | `rm_algebras_division_moufang_right` |
| `ALGEBRAS.OCTONION_TABLE_PRODUCT` | table 0 or 1, indices i and j from 0 to 7 | row of two numbers: sign, index | `rm_algebras_octonion_table_product` |
| `ALGEBRAS.IS_HURWITZ` | Four whole numbers, the doubled coordinates | numeric 0 or 1. Dimensionless | `rm_algebras_is_hurwitz` |
| `ALGEBRAS.IS_INTEGRAL_OCTONION` | Order 1 through 7 and eight doubled coordinates | numeric 0 or 1. Dimensionless | `rm_algebras_is_integral_octonion` |
| `ALGEBRAS.HURWITZ_MUL` | Two rows of four doubled coordinates | row of four, in the product of the input units | `rm_algebras_hurwitz_mul` |
| `ALGEBRAS.HURWITZ_NORM` | Row of four doubled coordinates | whole number norm, in squared input units | `rm_algebras_hurwitz_norm` |
| `ALGEBRAS.INTEGRAL_OCTONION_MUL` | Order 1 through 7 and two rows of eight doubled coordinates | row of eight, in the product of the input units | `rm_algebras_integral_octonion_mul` |
| `ALGEBRAS.OCTONION_NORM` | Order 1 through 7 and a row of eight doubled coordinates | whole number norm, in squared input units | `rm_algebras_octonion_norm` |
| `ALGEBRAS.HURWITZ_COUNT` | Whole number norm n 0 or more | count of Hurwitz quaternions of that norm. Dimensionless | `rm_algebras_hurwitz_count` |
| `ALGEBRAS.OCTONION_COUNT` | Whole number norm n 0 or more | count of integral octonions of that norm. Dimensionless | `rm_algebras_octonion_count` |
| `ALGEBRAS.HURWITZ_FOR_EACH` | Whole number norm n 0 or more | one row of all elements, four doubled coordinates each, in order. At most 4096 values | `rm_algebras_hurwitz_for_each` |
| `ALGEBRAS.OCTONION_FOR_EACH` | Order 1 through 7 and whole number norm | one row of all elements, eight doubled coordinates each. At most 4096 values | `rm_algebras_octonion_for_each` |
| `ALGEBRAS.HURWITZ_UNIT` | Index 0 through 23 | row of four doubled coordinates. Dimensionless | `rm_algebras_hurwitz_unit` |
| `ALGEBRAS.OCTONION_UNIT` | Order 1 through 7 and index 0 through 239 | row of eight doubled coordinates. Dimensionless | `rm_algebras_octonion_unit` |
| `ALGEBRAS.HURWITZ_NEAREST` | Row of four finite coordinates | the nearest Hurwitz quaternion as four doubled coordinates, in input units | `rm_algebras_hurwitz_nearest` |
| `ALGEBRAS.HURWITZ_NEAREST_EXACT` | Four whole numerators and four positive whole denominators | four doubled coordinates, in the units of numerator over denominator | `rm_algebras_hurwitz_nearest_exact` |
| `ALGEBRAS.OCTONION_NEAREST` | Order 1 through 7 and eight finite coordinates | eight doubled coordinates, in input units | `rm_algebras_octonion_nearest` |
| `ALGEBRAS.OCTONION_NEAREST_EXACT` | Order 1 through 7, eight whole numerators, eight positive whole denominators | eight doubled coordinates | `rm_algebras_octonion_nearest_exact` |
| `ALGEBRAS.HURWITZ_DIV_REM_RIGHT` | Two rows of four doubled coordinates a and b | row of quotient then remainder (8 values) with a = q b + r | `rm_algebras_hurwitz_div_rem_right` |
| `ALGEBRAS.HURWITZ_DIV_REM_LEFT` | Two rows of four doubled coordinates a and b | row of quotient then remainder (8 values) with a = b q + r | `rm_algebras_hurwitz_div_rem_left` |
| `ALGEBRAS.OCTONION_DIV_REM_RIGHT` | Order 1 through 7 and two rows of eight doubled coordinates | row of quotient then remainder (16 values), right division | `rm_algebras_octonion_div_rem_right` |
| `ALGEBRAS.OCTONION_DIV_REM_LEFT` | Order 1 through 7 and two rows of eight doubled coordinates | row of quotient then remainder (16 values), left division | `rm_algebras_octonion_div_rem_left` |
| `ALGEBRAS.ZERO_DIVISOR_WORK_LEN` | Levels 0 through 8 (values above 8 count as 8) | length of the work array. Dimensionless | `rm_algebras_zero_divisor_work_len` |
| `ALGEBRAS.IS_ZERO_DIVISOR_IN` | Signature gammas, side 0 (left) or 1 (right) and whole number coefficients | numeric 0 or 1. Dimensionless | `rm_algebras_is_zero_divisor_in` |
| `ALGEBRAS.IS_ZERO_DIVISOR_FLOAT_IN` | Signature gammas, side 0 or 1 and float coefficients | numeric 0 (no), 1 (yes) or 2 (unknown). Dimensionless | `rm_algebras_is_zero_divisor_float_in` |
| `ALGEBRAS.ANNIHILATOR_IN` | Signature gammas, side 0 or 1 and whole number coefficients | row [count, basis elements row by row]. Dimensionless | `rm_algebras_annihilator_in` |
| `ALGEBRAS.ANNIHILATOR_FLOAT_IN` | Signature gammas, side 0 or 1 and float coefficients | row [count, basis elements row by row]. Dimensionless | `rm_algebras_annihilator_float_in` |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISOR_COUNT` | Levels | row [elements, planes]. Dimensionless | `rm_algebras_two_term_zero_divisor_count` |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISOR_PLANES` | Levels | row [count, index pairs]. Dimensionless | `rm_algebras_two_term_zero_divisor_planes` |
| `ALGEBRAS.ANNIHILATOR_ANGLES` | Two sedenion rows of 16 coefficients | row of four angles in radians | `rm_algebras_annihilator_angles` |
| `ALGEBRAS.ZERO_DIVISOR_FROM_OCTONIONS` | Two rows of seven coefficients | row of 16 sedenion coefficients, in the product of the input units | `rm_algebras_zero_divisor_from_octonions` |
| `ALGEBRAS.DERIVATION_MATRIX` | Two rows of eight coefficients | 8 by 8 matrix, row by row in one row. Dimensionless | `rm_algebras_derivation_matrix` |
| `ALGEBRAS.IS_DERIVATION` | Matrix of 64 coefficients, row by row | numeric 0 or 1. Dimensionless | `rm_algebras_is_derivation` |
| `ALGEBRAS.IS_AUTOMORPHISM` | Matrix of 64 coefficients, row by row | numeric 0 or 1. Dimensionless | `rm_algebras_is_automorphism` |
| `ALGEBRAS.DERIVATION_BASIS` | No input | the 14 basis derivations, 64 values each, in one row. Dimensionless | `rm_algebras_derivation_basis` |
| `ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE` | Three rows of eight coefficients (24 values) | 8 by 8 matrix in one row. Dimensionless | `rm_algebras_automorphism_from_triple` |
| `ALGEBRAS.TRIALITY_MATRICES` | Row of eight coefficients | three 8 by 8 matrices in one row (192 values). Dimensionless | `rm_algebras_triality_matrices` |
| `ALGEBRAS.TRIALITY_IDENTITY_HOLDS` | Three rows of eight coefficients u, x, y | numeric 0 or 1. Dimensionless | `rm_algebras_triality_identity_holds` |
| `ALGEBRAS.DERIVATION_MATRIX_I64` | Two rows of eight whole numbers | 8 by 8 whole number matrix in one row. Dimensionless | `rm_algebras_derivation_matrix_i64` |
| `ALGEBRAS.IS_DERIVATION_I64` | Matrix of 64 whole numbers, row by row | numeric 0 or 1. Dimensionless | `rm_algebras_is_derivation_i64` |
| `ALGEBRAS.IS_AUTOMORPHISM_I64` | Matrix of 64 whole numbers, row by row | numeric 0 or 1. Dimensionless | `rm_algebras_is_automorphism_i64` |
| `ALGEBRAS.DERIVATION_BASIS_I64` | No input | the 14 whole number basis derivations, 64 values each, in one row. Dimensionless | `rm_algebras_derivation_basis_i64` |
| `ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_I64` | Three rows of eight whole numbers (24 values) | 8 by 8 whole number matrix in one row. Dimensionless | `rm_algebras_automorphism_from_triple_i64` |
| `ALGEBRAS.TRIALITY_MATRICES_I64` | Row of eight whole numbers | three 8 by 8 whole number matrices in one row. Dimensionless | `rm_algebras_triality_matrices_i64` |
| `ALGEBRAS.TRIALITY_IDENTITY_HOLDS_I64` | Three rows of eight whole numbers u, x, y | numeric 0 or 1. Dimensionless | `rm_algebras_triality_identity_holds_i64` |
| `ALGEBRAS.DERIVATION_DEFECT` | Matrix of 64 coefficients, row by row | defect as a number, in matrix units | `rm_algebras_derivation_defect` |
| `ALGEBRAS.AUTOMORPHISM_DEFECT` | Matrix of 64 coefficients, row by row | defect as a number, in matrix units | `rm_algebras_automorphism_defect` |
| `ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_FLOAT` | Three rows of eight coefficients (24 values) and a tolerance | 8 by 8 matrix in one row. Dimensionless | `rm_algebras_automorphism_from_triple_float` |
| `ALGEBRAS.EXP_DERIVATION` | Derivation matrix of 64 coefficients, row by row | row of the 64 matrix values then the defect. Dimensionless | `rm_algebras_exp_derivation` |

## Rotations, bounds and exact fractions

The functions ROTATE, ROTATION_TO_MATRIX, FROM_AXIS_ANGLE, ANGLE_BETWEEN, SLERP, INTERVAL_MUL, INTERVAL_INVERSE, INTERVAL_NORM, BIG_RATIO_NORMALIZE and BIG_RATIO_QUOTIENT are in the table above. The harness replays each one against the C library bit for bit and checks one error case each.
An interval row lists lo and hi for each part: for the quaternions (signature -1, -1) it has eight cells. A fraction is text, so that it can have any number of digits (up to 2000). The quotient of `1/3` and `2/9` is the text `3/2`.
Not in Excel: the expression walk (the functions that read an expression tree) stays out, because an Excel cell holds a value and no tree. The functions with a covariance (`_u`) take one standard deviation per coefficient (the covariance is diagonal); `DIV_RIGHT_U` and `DIV_LEFT_U` are in the table. The harness replays them against the C library.
The Office.js add-in (docs/excel.md) does not have these functions: its engine is the WebAssembly package, which does not export them. The XLL has them.

## Integral octonions, zero divisors and octonion symmetries

The 47 functions of `src/integral.rs`, `src/zero_divisors.rs` and `src/octonion_symmetry.rs` are in the table above, from `ALGEBRAS.IS_HURWITZ` to `ALGEBRAS.EXP_DERIVATION`. The harness replays each one bit for bit against the rows of the native producer (numbers 55 to 101).
An integral element is written in doubled coordinates: the value 1/2 is the whole number 1. Every whole number must be exact (at most 2^53 in size); a cell that is not a whole number, or a result beyond 2^53, gives `#NUM!`. A function that returns a list fills a range: the result is one row, and the cells spill to the right. A matrix goes in and out row by row in one row (64 cells for 8 by 8). `HURWITZ_FOR_EACH` and `OCTONION_FOR_EACH` give at most 4096 cells; a longer list gives `#NUM!`. The units of each function are in the table and in the function help.

Division with remainder of integral octonions: `=ALGEBRAS.OCTONION_DIV_REM_RIGHT(1, {9,5,3,7,1,1,1,1}, {4,2,0,0,0,0,0,0})` gives the row `4, 0, 0, 4, 0, 0, 0, 0, 1, 1, -1, -1, 1, 1, 1, 1`: the quotient q, then the remainder r, with a = q b + r. The norm of b is 5 and the norm of r is 2.

The zero divisors of dimension 32: the element e1 + e10 of the algebra of five doublings is a zero divisor. `=ALGEBRAS.IS_ZERO_DIVISOR_IN({-1,-1,-1,-1,-1}, 0, v)` gives 1 for the 32 cells `v` with 1 at index 1 and index 10. `=ALGEBRAS.ANNIHILATOR_IN({-1,-1,-1,-1,-1}, 0, v)` gives the count 8 first, then the 8 vectors of 32 cells. `=ALGEBRAS.TWO_TERM_ZERO_DIVISOR_COUNT(5)` gives the row `588, 294`: 588 elements in 294 planes.

## Errors

The XLL returns an Excel error value, never a crash. `#NUM!` means the input is invalid or the function has no value for it (a pole, a zero divisor, a range of the wrong size, a text cell, a number that is not finite). `#VALUE!` means the C library reported another kind of error (see [c-api.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md)).

## The declarations

The XLL needs the Excel C API types (XLOPER12 and the callback). The file `excel-xll/src/xll_abi.h` holds own declarations written from the public Excel C API reference (see `PROVENANCE.md`). No Microsoft SDK file is in the tree, and none is fetched. Static assertions pin the size (32 bytes) and the tag offset (24) of XLOPER12, so a wrong layout fails the build. The public reference pages are licensed CC BY 4.0; the declarations copy no text and no code from them.

## Example

The harness calls three UDFs of different modules (dual, exp_log and split_complex) and one `#NUM!` case (the square root of a negative dual value), and prints 12 significant digits. The block must equal the output.

<!-- expected output of the XLL harness example -->
```text
=ALGEBRAS.DUAL_SIN({0.5, 2}) = 0.479425538604, 1.75516512378
=ALGEBRAS.EXP({-1}, {0.5, 1}) = 0.890807904293, 1.38735111133
=ALGEBRAS.SPLIT_POLAR({2, 0.5}) = 1.9364916731, 0.255412811883
=ALGEBRAS.DUAL_SQRT({-1, 1}) = #NUM!
```

## Functions that the add-in does not offer

- `ratio_inverse`: an exact fraction has parts of 128 bits, and an Excel number has 53 bits. Use `ALGEBRAS.BIG_RATIO_QUOTIENT` with the text `1` as x.
- `associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic` and `left_determinant`: they take and give exact fractions with parts of 128 bits, and an Excel number has 53 bits. The add-in has no text form of them.
- `evaluate_u`: it takes a list of steps (a program) and a variable number of inputs with covariances; a sheet cell row has no good shape for that program.
- `error_kind`, `error_kind_name` and `version`: a cell shows an error value, not a code.

## Technical notes

### Build

The gate builds the XLL with the commands in `tools/gate.sh`: the C library for the Rust target `x86_64-pc-windows-gnu`, then mingw-w64 `x86_64-w64-mingw32-gcc` with `-shared`.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
- `clang-tidy` with `excel-xll/.clang-tidy`, and `cppcheck --platform=win64`.
- The harness `target/xll/harness.exe` runs under wine. It loads the XLL, checks every registration, calls each UDF, replays the fixture rows bit by bit and checks this document.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask to install Mono or Gecko.
- The exception syntax: under wine the harness uses the `x86_64-w64-mingw32` structured-exception (SEH) model; the XLL uses no C++ exceptions, and a C-library error becomes an Excel error value inside the UDF.

The harness keeps this document equal to the XLL: it requires every Excel name of the table above to occur in the text, and it compares the example below line by line.
