# ricemath-algebras, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

ricemath-algebras does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. In Excel you call the library with formulas that start with `ALGEBRAS.`, for example `=ALGEBRAS.NORM({-1},{3,4})`.

An *element* is one number of an algebra. You type it as a list of parts. A *signature* is a short list of -1, 0 and 1 that picks the algebra. `{-1}` gives complex numbers. `{-1,-1}` gives quaternions. `{1}` gives split-complex numbers. `{0}` gives dual numbers. A signature has at most 6 values, so an element has at most 64 parts.

## Install

The Excel add-in is in this repository. It is in no package registry, so you build it from a checkout. There are two kinds of add-in. Both give the same functions under the same names. Load only one of them, because two add-ins with the same names clash.

| | Office add-in | XLL add-in |
|---|---|---|
| Works in | Excel on the web, on the Mac and on Windows (any Excel that supports custom functions and a shared runtime) | Windows desktop Excel, 64-bit only |
| Needs | Node 22, Rust with `wasm32-unknown-unknown`, a local HTTPS web server | A built `.xll` file |
| Choose it when | You use a Mac or Excel on the web, or you want the easiest route | You use Windows desktop Excel and large sheets; it needs no web server |
| Install guide | This page | [The XLL page](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel-xll.md) |

Supported: the numbers are always double precision (`f64`). There is no integer or single-precision mode. The functions need no import line: after the add-in loads, type `=ALGEBRAS.` in a cell and Excel lists the names.

To install the Office add-in, build it from the repository root:

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-algebras-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_algebras_wasm.wasm target/wasm/
node excel/tools/addin.mjs build target/excel/dist
```

Then load it into Excel:

1. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a locally trusted certificate. You choose and set up the HTTPS server; the build does not start one.
2. Check that these addresses work: `/excel/src/functions.html`, `/excel/src/register.js` and `/excel/generated/functions.json`. The wasm module is `/excel/src/ricemath_algebras_wasm.wasm`.
3. In Excel choose **Insert > Add-ins > Upload My Add-in** and pick `target/excel/dist/excel/manifest.xml`.
4. Type a formula from this page. Leave empty cells below and to the right for the spilled result.

The addresses in `excel/manifest.xml` are `localhost` placeholders. For a shared use, copy the manifest and replace them with your own server. Nothing is published to AppSource or npm.

To install the XLL, follow [the XLL page](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel-xll.md).

## Quick start

Type a formula in a cell. A result that has many parts spills into the cells next to it. The examples use English Excel notation: commas separate arguments and the columns of a list. Semicolons separate rows. Other languages of Excel can need other separators.

This table shows five formulas and two error cells. Numbers use 12 significant digits. A column result shows its cells separated by semicolons. A row result shows its cells separated by commas. The text after the colon of an error is the hover message.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (columns separated by commas; rows by semicolons)
=ALGEBRAS.NORM({-1},{3,4}) | 25.0000000000
=ALGEBRAS.INVERSE({-1},{1,2}) | 0.200000000000; -0.400000000000
=ALGEBRAS.EXP({-1},{0,1}) | 0.540302305868; 0.841470984808
=ALGEBRAS.DUAL_SIN({0.5,1}) | 0.479425538604, 0.877582561890
=ALGEBRAS.SPLIT_POLAR({2,1}) | 1.73205080757; 0.549306144334
=ALGEBRAS.INVERSE({-1},{0,0}) | #NUM!: the element is 0
=ALGEBRAS.NORM({-1},{3}) | #VALUE!: wrong argument count
```

- `=ALGEBRAS.NORM({-1},{3,4})` gives `25`. The element `{3,4}` is the complex number 3 + 4i. Its norm is the square of its size.
- `=ALGEBRAS.INVERSE({-1},{0,0})` gives `#NUM!`. Zero has no inverse. Hover over the cell to read `the element is 0`.
- `=ALGEBRAS.NORM({-1},{3})` gives `#VALUE!`. A complex number needs 2 cells and the range has 1.

The program that makes this output is in the Technical notes at the end of this page. A test runs it and compares its output with the block above.

## Functions

Use the namespace `ALGEBRAS`: type `=ALGEBRAS.<NAME>(...)` in a cell.

**Inputs.** A range is a rectangular block of numbers, or an Excel array constant such as `{1,2;3,4}`. Excel reads it row by row, and the first part of an element is the real part. Every number must be finite. You give the units; the library does no unit conversion. A number with no unit has unit `1`. Angles are in radians (`rad`).

**The signature `sig`.** It is a range of at most six values, each -1, 0 or 1. With `k` values, an element has `n = 2^k` parts, at most 64. Each element range must have exactly `n` cells.

**Results.** Most vector results spill down one column. `BASIS_PRODUCT` and the dual functions return one row. Multiplication matrices and split-quaternion matrices spill as one column of row-major entries, not as a square block. Property tests return `TRUE` or `FALSE`. `TWO_TERM_ZERO_DIVISORS` returns one row `[total, ...pairs]`. Excel's own limits on spilling still apply.

The table is the index of the functions. Each link goes to the section of that function.

| Excel name and arguments | Arguments: units and ranges | Section |
|---|---|---|
| `ALGEBRAS.BASIS_PRODUCT(sig, i, j)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `i`: Dimensionless integer basis index, 0 through dimension minus one.; `j`: Dimensionless integer basis index, 0 through dimension minus one. | [BASIS_PRODUCT](#basis_product) |
| `ALGEBRAS.MUL(sig, a, b)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Finite algebra coordinates, exactly dimension entries, read row by row.; `b`: Finite algebra coordinates, exactly dimension entries, read row by row. | [MUL](#mul) |
| `ALGEBRAS.CONJ(sig, a)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Finite algebra coordinates, exactly dimension entries, read row by row. | [CONJ](#conj) |
| `ALGEBRAS.NORM(sig, a)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Finite algebra coordinates, exactly dimension entries, read row by row. | [NORM](#norm) |
| `ALGEBRAS.INVERSE(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row. | [INVERSE](#inverse) |
| `ALGEBRAS.DIV_RIGHT(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row. | [DIV_RIGHT](#div_right) |
| `ALGEBRAS.DIV_LEFT(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row. | [DIV_LEFT](#div_left) |
| `ALGEBRAS.COMMUTATOR(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row. | [COMMUTATOR](#commutator) |
| `ALGEBRAS.ASSOCIATOR(sig, a, b, c)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row.; `c`: Finite coordinates, exactly dimension entries, read row by row. | [ASSOCIATOR](#associator) |
| `ALGEBRAS.MOUFANG_LEFT(sig, x, y, z)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `x`: Finite coordinates, exactly dimension entries, read row by row.; `y`: Finite coordinates, exactly dimension entries, read row by row.; `z`: Finite coordinates, exactly dimension entries, read row by row. | [MOUFANG_LEFT](#moufang_left) |
| `ALGEBRAS.MOUFANG_RIGHT(sig, x, y, z)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `x`: Finite coordinates, exactly dimension entries, read row by row.; `y`: Finite coordinates, exactly dimension entries, read row by row.; `z`: Finite coordinates, exactly dimension entries, read row by row. | [MOUFANG_RIGHT](#moufang_right) |
| `ALGEBRAS.MOUFANG_MIDDLE(sig, x, y, z)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `x`: Finite coordinates, exactly dimension entries, read row by row.; `y`: Finite coordinates, exactly dimension entries, read row by row.; `z`: Finite coordinates, exactly dimension entries, read row by row. | [MOUFANG_MIDDLE](#moufang_middle) |
| `ALGEBRAS.EXP(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Dimensionless finite coordinates, exactly dimension entries, read row by row. | [EXP](#exp) |
| `ALGEBRAS.LN(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Dimensionless finite coordinates, exactly dimension entries, read row by row. | [LN](#ln) |
| `ALGEBRAS.DUAL_SIN(x)` | `x`: Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row. | [DUAL_SIN](#dual_sin) |
| `ALGEBRAS.DUAL_COS(x)` | `x`: Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row. | [DUAL_COS](#dual_cos) |
| `ALGEBRAS.DUAL_TAN(x)` | `x`: Finite [a,b], a in radians, away from poles; b the tangent seed. Two entries, read row by row. | [DUAL_TAN](#dual_tan) |
| `ALGEBRAS.DUAL_SINH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | [DUAL_SINH](#dual_sinh) |
| `ALGEBRAS.DUAL_COSH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | [DUAL_COSH](#dual_cosh) |
| `ALGEBRAS.DUAL_TANH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | [DUAL_TANH](#dual_tanh) |
| `ALGEBRAS.DUAL_ATAN(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | [DUAL_ATAN](#dual_atan) |
| `ALGEBRAS.DUAL_SQRT(x)` | `x`: Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row. | [DUAL_SQRT](#dual_sqrt) |
| `ALGEBRAS.DUAL_POWF(x, p)` | `x`: Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row.; `p`: Finite dimensionless real exponent. | [DUAL_POWF](#dual_powf) |
| `ALGEBRAS.DUAL_ASIN(x)` | `x`: Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. | [DUAL_ASIN](#dual_asin) |
| `ALGEBRAS.DUAL_ACOS(x)` | `x`: Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. | [DUAL_ACOS](#dual_acos) |
| `ALGEBRAS.DUAL_ASINH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | [DUAL_ASINH](#dual_asinh) |
| `ALGEBRAS.DUAL_ACOSH(x)` | `x`: Finite dimensionless [a,b], a > 1, b the tangent seed. Two entries, read row by row. | [DUAL_ACOSH](#dual_acosh) |
| `ALGEBRAS.DUAL_ATANH(x)` | `x`: Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. | [DUAL_ATANH](#dual_atanh) |
| `ALGEBRAS.DUAL_EXP_M1(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | [DUAL_EXP_M1](#dual_exp_m1) |
| `ALGEBRAS.DUAL_LN_1P(x)` | `x`: Finite dimensionless [a,b], a > -1, b the tangent seed. Two entries, read row by row. | [DUAL_LN_1P](#dual_ln_1p) |
| `ALGEBRAS.POWF(sig, a, p)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. Domain of ln, including for p = 0.; `p`: Finite dimensionless exponent. | [POWF](#powf) |
| `ALGEBRAS.SIN(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | [SIN](#sin) |
| `ALGEBRAS.COS(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | [COS](#cos) |
| `ALGEBRAS.SINH(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | [SINH](#sinh) |
| `ALGEBRAS.COSH(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | [COSH](#cosh) |
| `ALGEBRAS.LEFT_MUL_MATRIX(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coefficients in input units, exactly dimension entries, read row by row. | [LEFT_MUL_MATRIX](#left_mul_matrix) |
| `ALGEBRAS.RIGHT_MUL_MATRIX(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coefficients in input units, exactly dimension entries, read row by row. | [RIGHT_MUL_MATRIX](#right_mul_matrix) |
| `ALGEBRAS.CROSS7(u, v)` | `u`: Seven finite coordinates in input units and octonion basis order, read row by row.; `v`: Seven finite coordinates in input units and octonion basis order, read row by row. | [CROSS7](#cross7) |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISORS(sig, capacity)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `capacity`: Dimensionless integer from 0 through 2796202; zero counts only. | [TWO_TERM_ZERO_DIVISORS](#two_term_zero_divisors) |
| `ALGEBRAS.IS_ZERO_DIVISOR_PAIR(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coefficients in input units, exactly dimension entries, read row by row.; `b`: Finite coefficients in input units, exactly dimension entries, read row by row. | [IS_ZERO_DIVISOR_PAIR](#is_zero_divisor_pair) |
| `ALGEBRAS.IS_COMMUTATIVE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | [IS_COMMUTATIVE](#is_commutative) |
| `ALGEBRAS.IS_ASSOCIATIVE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | [IS_ASSOCIATIVE](#is_associative) |
| `ALGEBRAS.IS_ALTERNATIVE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | [IS_ALTERNATIVE](#is_alternative) |
| `ALGEBRAS.IS_FLEXIBLE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | [IS_FLEXIBLE](#is_flexible) |
| `ALGEBRAS.IS_COMPOSITION(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | [IS_COMPOSITION](#is_composition) |
| `ALGEBRAS.SPLIT_POLAR(z)` | `z`: Finite [z0,z1], z0 > &#124;z1&#124;, same units. Read row by row. | [SPLIT_POLAR](#split_polar) |
| `ALGEBRAS.TO_NULL_BASIS(z)` | `z`: Two finite coefficients with the same units. Read row by row. | [TO_NULL_BASIS](#to_null_basis) |
| `ALGEBRAS.FROM_NULL_BASIS(p)` | `p`: Two finite null-basis coefficients with the same units. Read row by row. | [FROM_NULL_BASIS](#from_null_basis) |
| `ALGEBRAS.SPLIT_SQRT(z)` | `z`: Finite [z0,z1], z0 >= &#124;z1&#124;. Read row by row. | [SPLIT_SQRT](#split_sqrt) |
| `ALGEBRAS.SPLIT_SIN(z)` | `z`: Two finite angles in radians. Read row by row. | [SPLIT_SIN](#split_sin) |
| `ALGEBRAS.SPLIT_COS(z)` | `z`: Two finite angles in radians. Read row by row. | [SPLIT_COS](#split_cos) |
| `ALGEBRAS.SPLIT_QUATERNION_TO_MATRIX(q)` | `q`: Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row. | [SPLIT_QUATERNION_TO_MATRIX](#split_quaternion_to_matrix) |
| `ALGEBRAS.SPLIT_QUATERNION_FROM_MATRIX(m)` | `m`: Four finite row-major 2 by 2 matrix entries; no prescribed units. Read row by row. | [SPLIT_QUATERNION_FROM_MATRIX](#split_quaternion_from_matrix) |
| `ALGEBRAS.SPLIT_QUATERNION_KIND(q)` | `q`: Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row. | [SPLIT_QUATERNION_KIND](#split_quaternion_kind) |
| `ALGEBRAS.SPLIT_FROM_POLAR(rho, phi)` | `rho`: Finite radius >= 0, in output units.; `phi`: Finite dimensionless rapidity. | [SPLIT_FROM_POLAR](#split_from_polar) |
| `ALGEBRAS.IS_HURWITZ(x)` | `x`: Four whole numbers, the doubled coordinates, read row by row. | [IS_HURWITZ](#is_hurwitz) |
| `ALGEBRAS.IS_INTEGRAL_OCTONION(order, x)` | `order`: Dimensionless integer order, 1 through 7.; `x`: Eight whole numbers, the doubled coordinates, read row by row. | [IS_INTEGRAL_OCTONION](#is_integral_octonion) |
| `ALGEBRAS.HURWITZ_MUL(a, b)` | `a`: Four whole numbers, the doubled coordinates, read row by row.; `b`: Four whole numbers, the doubled coordinates, read row by row. | [HURWITZ_MUL](#hurwitz_mul) |
| `ALGEBRAS.HURWITZ_NORM(a)` | `a`: Four whole numbers, the doubled coordinates, read row by row. | [HURWITZ_NORM](#hurwitz_norm) |
| `ALGEBRAS.INTEGRAL_OCTONION_MUL(order, a, b)` | `order`: Dimensionless integer order, 1 through 7.; `a`: Eight whole numbers, the doubled coordinates, read row by row.; `b`: Eight whole numbers, the doubled coordinates, read row by row. | [INTEGRAL_OCTONION_MUL](#integral_octonion_mul) |
| `ALGEBRAS.OCTONION_NORM(order, a)` | `order`: Dimensionless integer order, 1 through 7.; `a`: Eight whole numbers, the doubled coordinates, read row by row. | [OCTONION_NORM](#octonion_norm) |
| `ALGEBRAS.HURWITZ_COUNT(n)` | `n`: Dimensionless non-negative whole number norm. | [HURWITZ_COUNT](#hurwitz_count) |
| `ALGEBRAS.OCTONION_COUNT(n)` | `n`: Dimensionless non-negative whole number norm. | [OCTONION_COUNT](#octonion_count) |
| `ALGEBRAS.HURWITZ_FOR_EACH(n)` | `n`: Dimensionless non-negative whole number norm. | [HURWITZ_FOR_EACH](#hurwitz_for_each) |
| `ALGEBRAS.OCTONION_FOR_EACH(order, n)` | `order`: Dimensionless integer order, 1 through 7.; `n`: Dimensionless non-negative whole number norm. | [OCTONION_FOR_EACH](#octonion_for_each) |
| `ALGEBRAS.HURWITZ_UNIT(index)` | `index`: Dimensionless integer index, 0 through 23. | [HURWITZ_UNIT](#hurwitz_unit) |
| `ALGEBRAS.OCTONION_UNIT(order, index)` | `order`: Dimensionless integer order, 1 through 7.; `index`: Dimensionless integer index, 0 through 239. | [OCTONION_UNIT](#octonion_unit) |
| `ALGEBRAS.HURWITZ_NEAREST(p)` | `p`: Four finite coordinates, read row by row. | [HURWITZ_NEAREST](#hurwitz_nearest) |
| `ALGEBRAS.HURWITZ_NEAREST_EXACT(num, den)` | `num`: Four whole numerators, read row by row.; `den`: Four positive whole denominators, read row by row. | [HURWITZ_NEAREST_EXACT](#hurwitz_nearest_exact) |
| `ALGEBRAS.OCTONION_NEAREST(order, p)` | `order`: Dimensionless integer order, 1 through 7.; `p`: Eight finite coordinates, read row by row. | [OCTONION_NEAREST](#octonion_nearest) |
| `ALGEBRAS.OCTONION_NEAREST_EXACT(order, num, den)` | `order`: Dimensionless integer order, 1 through 7.; `num`: Eight whole numerators, read row by row.; `den`: Eight positive whole denominators, read row by row. | [OCTONION_NEAREST_EXACT](#octonion_nearest_exact) |
| `ALGEBRAS.HURWITZ_DIV_REM_RIGHT(a, b)` | `a`: Four whole numbers, the doubled coordinates, read row by row.; `b`: Four whole numbers, the doubled coordinates, read row by row. | [HURWITZ_DIV_REM_RIGHT](#hurwitz_div_rem_right) |
| `ALGEBRAS.HURWITZ_DIV_REM_LEFT(a, b)` | `a`: Four whole numbers, the doubled coordinates, read row by row.; `b`: Four whole numbers, the doubled coordinates, read row by row. | [HURWITZ_DIV_REM_LEFT](#hurwitz_div_rem_left) |
| `ALGEBRAS.OCTONION_DIV_REM_RIGHT(order, a, b)` | `order`: Dimensionless integer order, 1 through 7.; `a`: Eight whole numbers, the doubled coordinates, read row by row.; `b`: Eight whole numbers, the doubled coordinates, read row by row. | [OCTONION_DIV_REM_RIGHT](#octonion_div_rem_right) |
| `ALGEBRAS.OCTONION_DIV_REM_LEFT(order, a, b)` | `order`: Dimensionless integer order, 1 through 7.; `a`: Eight whole numbers, the doubled coordinates, read row by row.; `b`: Eight whole numbers, the doubled coordinates, read row by row. | [OCTONION_DIV_REM_LEFT](#octonion_div_rem_left) |
| `ALGEBRAS.ZERO_DIVISOR_WORK_LEN(levels)` | `levels`: Dimensionless integer number of doublings. 0 through 6. | [ZERO_DIVISOR_WORK_LEN](#zero_divisor_work_len) |
| `ALGEBRAS.IS_ZERO_DIVISOR_IN(sig, side, v)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `side`: Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).; `v`: Whole coordinates, exactly dimension entries, read row by row. | [IS_ZERO_DIVISOR_IN](#is_zero_divisor_in) |
| `ALGEBRAS.IS_ZERO_DIVISOR_FLOAT_IN(sig, side, v)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `side`: Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).; `v`: Finite coordinates, exactly dimension entries, read row by row. | [IS_ZERO_DIVISOR_FLOAT_IN](#is_zero_divisor_float_in) |
| `ALGEBRAS.ANNIHILATOR_IN(sig, side, v)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `side`: Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).; `v`: Whole coordinates, exactly dimension entries, read row by row. | [ANNIHILATOR_IN](#annihilator_in) |
| `ALGEBRAS.ANNIHILATOR_FLOAT_IN(sig, side, v)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `side`: Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0).; `v`: Finite coordinates, exactly dimension entries, read row by row. | [ANNIHILATOR_FLOAT_IN](#annihilator_float_in) |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISOR_COUNT(levels)` | `levels`: Dimensionless integer number of doublings. 1 through 6. | [TWO_TERM_ZERO_DIVISOR_COUNT](#two_term_zero_divisor_count) |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISOR_PLANES(levels)` | `levels`: Dimensionless integer number of doublings. 1 through 6. | [TWO_TERM_ZERO_DIVISOR_PLANES](#two_term_zero_divisor_planes) |
| `ALGEBRAS.ANNIHILATOR_ANGLES(v, u)` | `v`: Sixteen finite coordinates of a sedenion zero divisor, read row by row.; `u`: Sixteen finite coordinates of a sedenion zero divisor, read row by row. | [ANNIHILATOR_ANGLES](#annihilator_angles) |
| `ALGEBRAS.ZERO_DIVISOR_FROM_OCTONIONS(a, b)` | `a`: Seven coefficients e1 to e7 of unit length, read row by row.; `b`: Seven coefficients e1 to e7 of unit length, orthogonal to a, read row by row. | [ZERO_DIVISOR_FROM_OCTONIONS](#zero_divisor_from_octonions) |
| `ALGEBRAS.DERIVATION_MATRIX(a, b)` | `a`: Eight finite coefficients e0 to e7, read row by row.; `b`: Eight finite coefficients e0 to e7, read row by row. | [DERIVATION_MATRIX](#derivation_matrix) |
| `ALGEBRAS.IS_DERIVATION(m)` | `m`: Sixty-four finite entries of an 8 by 8 matrix, read row by row. | [IS_DERIVATION](#is_derivation) |
| `ALGEBRAS.IS_AUTOMORPHISM(m)` | `m`: Sixty-four finite entries of an 8 by 8 matrix, read row by row. | [IS_AUTOMORPHISM](#is_automorphism) |
| `ALGEBRAS.DERIVATION_BASIS()` | none | [DERIVATION_BASIS](#derivation_basis) |
| `ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE(u)` | `u`: Twenty-four finite coefficients: three octonions of eight, read row by row. | [AUTOMORPHISM_FROM_TRIPLE](#automorphism_from_triple) |
| `ALGEBRAS.TRIALITY_MATRICES(u)` | `u`: Eight finite coefficients e0 to e7, read row by row. | [TRIALITY_MATRICES](#triality_matrices) |
| `ALGEBRAS.TRIALITY_IDENTITY_HOLDS(u, x, y)` | `u`: Eight finite coefficients e0 to e7, read row by row.; `x`: Eight finite coefficients e0 to e7, read row by row.; `y`: Eight finite coefficients e0 to e7, read row by row. | [TRIALITY_IDENTITY_HOLDS](#triality_identity_holds) |
| `ALGEBRAS.DERIVATION_MATRIX_I64(a, b)` | `a`: Eight whole numbers e0 to e7, read row by row.; `b`: Eight whole numbers e0 to e7, read row by row. | [DERIVATION_MATRIX_I64](#derivation_matrix_i64) |
| `ALGEBRAS.IS_DERIVATION_I64(m)` | `m`: Sixty-four whole numbers of an 8 by 8 matrix, read row by row. | [IS_DERIVATION_I64](#is_derivation_i64) |
| `ALGEBRAS.IS_AUTOMORPHISM_I64(m)` | `m`: Sixty-four whole numbers of an 8 by 8 matrix, read row by row. | [IS_AUTOMORPHISM_I64](#is_automorphism_i64) |
| `ALGEBRAS.DERIVATION_BASIS_I64()` | none | [DERIVATION_BASIS_I64](#derivation_basis_i64) |
| `ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_I64(u)` | `u`: Twenty-four whole numbers: three octonions of eight, read row by row. | [AUTOMORPHISM_FROM_TRIPLE_I64](#automorphism_from_triple_i64) |
| `ALGEBRAS.TRIALITY_MATRICES_I64(u)` | `u`: Eight whole numbers e0 to e7, read row by row. | [TRIALITY_MATRICES_I64](#triality_matrices_i64) |
| `ALGEBRAS.TRIALITY_IDENTITY_HOLDS_I64(u, x, y)` | `u`: Eight whole numbers e0 to e7, read row by row.; `x`: Eight whole numbers e0 to e7, read row by row.; `y`: Eight whole numbers e0 to e7, read row by row. | [TRIALITY_IDENTITY_HOLDS_I64](#triality_identity_holds_i64) |
| `ALGEBRAS.DERIVATION_DEFECT(m)` | `m`: Sixty-four finite entries of an 8 by 8 matrix, read row by row. | [DERIVATION_DEFECT](#derivation_defect) |
| `ALGEBRAS.AUTOMORPHISM_DEFECT(m)` | `m`: Sixty-four finite entries of an 8 by 8 matrix, read row by row. | [AUTOMORPHISM_DEFECT](#automorphism_defect) |
| `ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_FLOAT(u, tol)` | `u`: Twenty-four finite coefficients: three octonions of eight, read row by row.; `tol`: Finite non-negative tolerance of the checks, in input units. | [AUTOMORPHISM_FROM_TRIPLE_FLOAT](#automorphism_from_triple_float) |
| `ALGEBRAS.EXP_DERIVATION(d)` | `d`: Sixty-four finite entries of an 8 by 8 matrix, read row by row. | [EXP_DERIVATION](#exp_derivation) |
| `ALGEBRAS.CHECK_EXPRESSION(inputCount, steps)` | `inputCount`: Dimensionless whole number of inputs of the expression.; `steps`: Whole numbers, one per step, read row by row: k from 0 is input k, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 inverse. | [CHECK_EXPRESSION](#check_expression) |
| `ALGEBRAS.LEFT_BRACKETING(n)` | `n`: Dimensionless whole number of factors, 1 or more. | [LEFT_BRACKETING](#left_bracketing) |
| `ALGEBRAS.RIGHT_BRACKETING(n)` | `n`: Dimensionless whole number of factors, 1 or more. | [RIGHT_BRACKETING](#right_bracketing) |
| `ALGEBRAS.BALANCED_BRACKETING(n)` | `n`: Dimensionless whole number of factors, 1 or more. | [BALANCED_BRACKETING](#balanced_bracketing) |
| `ALGEBRAS.BRACKETING_COUNT(n)` | `n`: Dimensionless whole number of factors, 1 or more. | [BRACKETING_COUNT](#bracketing_count) |
| `ALGEBRAS.NEXT_BRACKETING(word)` | `word`: Whole numbers of a bracketing, one per step, read row by row: k from 0 is input k, -1 is multiply. | [NEXT_BRACKETING](#next_bracketing) |
| `ALGEBRAS.CONJ_INTERVAL(sig, a)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units. | [CONJ_INTERVAL](#conj_interval) |
| `ALGEBRAS.ASSOCIATOR_INTERVAL(sig, a, b, c)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units.; `b`: Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units.; `c`: Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units. | [ASSOCIATOR_INTERVAL](#associator_interval) |
| `ALGEBRAS.EVALUATE_INTERVAL(sig, steps, inputCount, inputs)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `steps`: Whole numbers, one per step, read row by row: k from 0 is input k, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 inverse.; `inputCount`: Dimensionless whole number of inputs of the expression.; `inputs`: Lower and upper end of each coefficient of each input, one input after the other, read row by row, in input units. | [EVALUATE_INTERVAL](#evaluate_interval) |
| `ALGEBRAS.PRODUCT_ALL_ORDERS_INTERVAL(sig, count, factors)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `count`: Dimensionless whole number of factors, 1 or more.; `factors`: Lower and upper end of each coefficient of each factor, one factor after the other, read row by row, in input units. | [PRODUCT_ALL_ORDERS_INTERVAL](#product_all_orders_interval) |
| `ALGEBRAS.LARGE_MUL(sig, a, b)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.; `a`: Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.; `b`: Finite coordinates, same length as a, read row by row. | [LARGE_MUL](#large_mul) |
| `ALGEBRAS.LARGE_MUL_FAST(sig, a, b)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.; `a`: Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.; `b`: Finite coordinates, same length as a, read row by row. | [LARGE_MUL_FAST](#large_mul_fast) |
| `ALGEBRAS.LARGE_MUL_DIRECT(sig, a, b)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.; `a`: Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row.; `b`: Finite coordinates, same length as a, read row by row. | [LARGE_MUL_DIRECT](#large_mul_direct) |
| `ALGEBRAS.LARGE_CONJ(sig, a)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.; `a`: Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. | [LARGE_CONJ](#large_conj) |
| `ALGEBRAS.LARGE_NORM(sig, a)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell.; `a`: Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. | [LARGE_NORM](#large_norm) |
| `ALGEBRAS.LARGE_WORK_LEN(n)` | `n`: Dimensionless, a power of 2 from 2 to 4096. | [LARGE_WORK_LEN](#large_work_len) |
| `ALGEBRAS.LARGE_FAST_MULT_COUNT(sig)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row. | [LARGE_FAST_MULT_COUNT](#large_fast_mult_count) |
| `ALGEBRAS.LARGE_MULT_COUNT(sig)` | `sig`: Dimensionless gammas, -1 or 1, level 1 first, read row by row. | [LARGE_MULT_COUNT](#large_mult_count) |
| `ALGEBRAS.ROTATION_FROM_MATRIX(matrix)` | `matrix`: Nine finite entries of a proper rotation matrix, read row by row; dimensionless. | [ROTATION_FROM_MATRIX](#rotation_from_matrix) |
| `ALGEBRAS.TO_AXIS_ANGLE(q)` | `q`: Four finite coefficients [w,x,y,z], not all zero; dimensionless. | [TO_AXIS_ANGLE](#to_axis_angle) |
| `ALGEBRAS.FROM_ROTATION_VECTOR(vector)` | `vector`: Three finite entries: the direction is the axis, the length is the angle in radians. | [FROM_ROTATION_VECTOR](#from_rotation_vector) |
| `ALGEBRAS.TO_ROTATION_VECTOR(q)` | `q`: Four finite coefficients [w,x,y,z], not all zero; dimensionless. | [TO_ROTATION_VECTOR](#to_rotation_vector) |
| `ALGEBRAS.FROM_EULER(angles, order)` | `angles`: Three finite angles in radians, applied in the order of the letters.; `order`: Whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz. | [FROM_EULER](#from_euler) |
| `ALGEBRAS.TO_EULER(q, order)` | `q`: Four finite coefficients [w,x,y,z], not all zero; dimensionless.; `order`: Whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz. | [TO_EULER](#to_euler) |
| `ALGEBRAS.MEAN_ROTATION(quaternions, weights)` | `quaternions`: Finite quaternions [w,x,y,z], one per row, not all zero; dimensionless.; `weights`: Finite non-negative weights, one per quaternion, with a positive sum. | [MEAN_ROTATION](#mean_rotation) |
| `ALGEBRAS.ASSOCIATOR_EXACT(sig, a_num, a_den, b_num, b_den, c_num, c_den)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a_num`: Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row.; `a_den`: Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row.; `b_num`: Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row.; `b_den`: Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row.; `c_num`: Numerators of the c fractions. Whole numbers, exactly dimension entries, read row by row.; `c_den`: Denominators (not zero) of the c fractions. Whole numbers, exactly dimension entries, read row by row. | [ASSOCIATOR_EXACT](#associator_exact) |
| `ALGEBRAS.INVERSE_EXACT(sig, a_num, a_den)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a_num`: Numerators of the fractions. Whole numbers, exactly dimension entries, read row by row.; `a_den`: Denominators (not zero) of the fractions. Whole numbers, exactly dimension entries, read row by row. | [INVERSE_EXACT](#inverse_exact) |
| `ALGEBRAS.DIV_RIGHT_EXACT(sig, a_num, a_den, b_num, b_den)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a_num`: Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row.; `a_den`: Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row.; `b_num`: Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row.; `b_den`: Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row. | [DIV_RIGHT_EXACT](#div_right_exact) |
| `ALGEBRAS.DIV_LEFT_EXACT(sig, a_num, a_den, b_num, b_den)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a_num`: Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row.; `a_den`: Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row.; `b_num`: Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row.; `b_den`: Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row. | [DIV_LEFT_EXACT](#div_left_exact) |
| `ALGEBRAS.ZERO_DIVISOR_QUARTIC(v)` | `v`: Sixteen whole numbers, read row by row. | [ZERO_DIVISOR_QUARTIC](#zero_divisor_quartic) |
| `ALGEBRAS.LEFT_DETERMINANT(v)` | `v`: Sixteen whole numbers, read row by row. | [LEFT_DETERMINANT](#left_determinant) |
| `ALGEBRAS.DIV_RIGHT_U(sig, a, b, cov_a, cov_b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row.; `cov_a`: Finite covariance of a, dimension squared entries, read row by row.; `cov_b`: Finite covariance of b, dimension squared entries, read row by row. | [DIV_RIGHT_U](#div_right_u) |
| `ALGEBRAS.DIV_LEFT_U(sig, a, b, cov_a, cov_b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row.; `cov_a`: Finite covariance of a, dimension squared entries, read row by row.; `cov_b`: Finite covariance of b, dimension squared entries, read row by row. | [DIV_LEFT_U](#div_left_u) |
| `ALGEBRAS.EVALUATE_U(sig, steps, count, inputs, covs)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `steps`: Step codes, read row by row: an input number from 0, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 invert.; `count`: Dimensionless whole number of inputs.; `inputs`: Finite coordinates, count times dimension entries, read row by row.; `covs`: Finite covariances, count times dimension squared entries, read row by row. | [EVALUATE_U](#evaluate_u) |

Rules for the domain of the functions:

- `INVERSE` needs a norm that is not zero. Both quotients `DIV_RIGHT` and `DIV_LEFT` need `N(b) != 0`.
- For `LN`, write the element as `r+v`, with `q=N(v)` and `t=sqrt(abs(q))`. If `q>0` the vector branch is defined. If `q<0` it needs `r>t`. If `q=0` it needs `r>0`. Zero and negative real elements have no principal value.
- `POWF` uses the same domain as `LN`, also for an integer exponent and for `p=0`.
- The dual inverse trigonometric functions exclude the points where the slope is infinite. `DUAL_SQRT` needs `a>0`, also when the slope seed is zero.
- `SPLIT_SQRT` accepts the boundary `z0=abs(z1)`.
- `SPLIT_QUATERNION_KIND` returns 1 for elliptic, 0 for parabolic and -1 for hyperbolic.

### `BASIS_PRODUCT`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

- **Call:** `=ALGEBRAS.BASIS_PRODUCT(sig, i, j)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `i` | number | 1 (no unit) | first basis index | Dimensionless integer basis index, 0 through dimension minus one. |
| `j` | number | 1 (no unit) | second basis index | Dimensionless integer basis index, 0 through dimension minus one. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.
- **Errors:**
  - `#NUM!`: `i` or `j` is outside its range . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.BASIS_PRODUCT({-1,-1},1,2) | 1.00000000000, 3.00000000000
```

- **Method:** Follows the doubling rule block by block.

### `MUL`

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

- **Call:** `=ALGEBRAS.MUL(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite algebra coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite algebra coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: unit of `a` times unit of `b`. The product.
- **Errors:**
  - `#NUM!`: an input has the wrong length, or holds NaN or infinity ; or a number gets too big for the type, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.MUL({-1,-1},{1,2,3,4},{5,6,7,8}) | -60.0000000000; 12.0000000000; 30.0000000000; 24.0000000000
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `CONJ`

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

- **Call:** `=ALGEBRAS.CONJ(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite algebra coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: same as `a`. The conjugate.
- **Errors:**
  - `#NUM!`: `a` has the wrong length or holds NaN or infinity ; an `i64` part is the smallest `i64` and cannot change sign . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.CONJ({-1,-1},{1,2,3,4}) | 1.00000000000; -2.00000000000; -3.00000000000; -4.00000000000
```

- **Method:** Negates every part except the first.

### `NORM`

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

- **Call:** `=ALGEBRAS.NORM(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite algebra coordinates, exactly dimension entries, read row by row. |

- **Result:** One cell. Unit: unit of `a`, squared. One number, the norm of `a`.
- **Errors:**
  - `#NUM!`: `a` has the wrong length or holds NaN or infinity ; a square or a sum gets too big . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.NORM({-1,-1},{1,2,3,4}) | 30.0000000000
```

- **Method:** Adds each part squared, weighted by the signature.

### `INVERSE`

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

- **Call:** `=ALGEBRAS.INVERSE(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: inverse of the unit of `a`. The inverse.
- **Errors:**
  - `#NUM!`: an input is invalid ; `a` is zero, its norm is zero, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.INVERSE({-1,-1},{1,2,3,4}) | 0.0333333333333; -0.0666666666667; -0.100000000000; -0.133333333333
```

- **Method:** Divides the conjugate by the norm.

### `DIV_RIGHT`

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

- **Call:** `=ALGEBRAS.DIV_RIGHT(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: unit of `a` divided by unit of `b`. The quotient.
- **Errors:**
  - `#NUM!`: an input is invalid ; `b` has no inverse or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DIV_RIGHT({-1,-1},{1,2,3,4},{0,1,0,0}) | 2.00000000000; -1.00000000000; -4.00000000000; 3.00000000000
```

- **Method:** Multiplies `a` by the inverse of `b`.

### `DIV_LEFT`

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

- **Call:** `=ALGEBRAS.DIV_LEFT(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: unit of `a` divided by unit of `b`. The quotient.
- **Errors:**
  - `#NUM!`: an input is invalid ; `b` has no inverse or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DIV_LEFT({-1,-1},{1,2,3,4},{0,1,0,0}) | 2.00000000000; -1.00000000000; 4.00000000000; -3.00000000000
```

- **Method:** Multiplies the inverse of `b` by `a`.

### `COMMUTATOR`

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

- **Call:** `=ALGEBRAS.COMMUTATOR(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: unit of `a` times unit of `b`. `a*b - b*a`.
- **Errors:**
  - `#NUM!`: an input has the wrong length, or holds NaN or infinity ; or a number gets too big for the type, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.COMMUTATOR({-1,-1},{0,1,0,0},{0,0,1,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 2.00000000000
```

- **Method:** Computes both products and subtracts.

### `ASSOCIATOR`

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

- **Call:** `=ALGEBRAS.ASSOCIATOR(sig, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `c` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 8 cells (it spills down). Unit: product of the three units. `(a*b)*c - a*(b*c)`.
- **Errors:**
  - `#NUM!`: an input has the wrong length, or holds NaN or infinity ; or a number gets too big for the type, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ASSOCIATOR({-1,-1,-1},{0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 2.00000000000
```

- **Method:** Computes both groupings and subtracts.

### `MOUFANG_LEFT`

**In plain words:** Checks the left Moufang identity for three elements. The answer is zero in every part when the algebra obeys the identity. Use it to test whether an algebra is well behaved.

- **Call:** `=ALGEBRAS.MOUFANG_LEFT(sig, x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `x` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `y` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `z` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 8 cells (it spills down). Unit: product of the three units. The difference of the two sides of the left Moufang identity, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or a range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.MOUFANG_LEFT({-1,-1,-1},{0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Computes both sides of the identity with the algebra product and subtracts them.

### `MOUFANG_RIGHT`

**In plain words:** Checks the right Moufang identity for three elements. The answer is zero in every part when the algebra obeys the identity.

- **Call:** `=ALGEBRAS.MOUFANG_RIGHT(sig, x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `x` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `y` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `z` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 8 cells (it spills down). Unit: product of the three units. The difference of the two sides of the right Moufang identity, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or a range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.MOUFANG_RIGHT({-1,-1,-1},{0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Computes both sides of the identity with the algebra product and subtracts them.

### `MOUFANG_MIDDLE`

**In plain words:** Checks the middle Moufang identity for three elements. The answer is zero in every part when the algebra obeys the identity.

- **Call:** `=ALGEBRAS.MOUFANG_MIDDLE(sig, x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `x` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `y` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |
| `z` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 8 cells (it spills down). Unit: product of the three units. The difference of the two sides of the middle Moufang identity, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or a range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.MOUFANG_MIDDLE({-1,-1,-1},{0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Computes both sides of the identity with the algebra product and subtracts them.

### `EXP`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

- **Call:** `=ALGEBRAS.EXP(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Dimensionless finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). The exponential.
- **Errors:**
  - `#NUM!`: an input has the wrong length, or holds NaN or infinity ; or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.EXP({-1},{0,1}) | 0.540302305868; 0.841470984808
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `LN`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

- **Call:** `=ALGEBRAS.LN(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Dimensionless finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). The logarithm.
- **Errors:**
  - `#NUM!`: `a` has the wrong length or holds NaN or infinity ; `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.LN({-1},{1,1}) | 0.346573590280; 0.785398163397
```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `DUAL_SIN`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_SIN(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | rad | dual number `[value, slope]` | Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_SIN({0.5,1}) | 0.479425538604, 0.877582561890
```

- **Method:** Uses the rule that the slope of sine is cosine.

### `DUAL_COS`

**In plain words:** Gives the cosine of a number and its slope.

- **Call:** `=ALGEBRAS.DUAL_COS(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | rad | dual number `[value, slope]` | Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_COS({0.5,1}) | 0.877582561890, -0.479425538604
```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `DUAL_TAN`

**In plain words:** Gives the tangent of a number and its slope.

- **Call:** `=ALGEBRAS.DUAL_TAN(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | rad | dual number `[value, slope]` | Finite [a,b], a in radians, away from poles; b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_TAN({0.5,1}) | 0.546302489844, 1.29844641041
```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `DUAL_SINH`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

- **Call:** `=ALGEBRAS.DUAL_SINH(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_SINH({0.5,1}) | 0.521095305494, 1.12762596521
```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `DUAL_COSH`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

- **Call:** `=ALGEBRAS.DUAL_COSH(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_COSH({0.5,1}) | 1.12762596521, 0.521095305494
```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `DUAL_TANH`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

- **Call:** `=ALGEBRAS.DUAL_TANH(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_TANH({0.5,1}) | 0.462117157260, 0.786447732966
```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `DUAL_ATAN`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

- **Call:** `=ALGEBRAS.DUAL_ATAN(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity , or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_ATAN({0.5,1}) | 0.463647609001, 0.800000000000
```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `DUAL_SQRT`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

- **Call:** `=ALGEBRAS.DUAL_SQRT(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | your choice; the result uses the same unit | dual number `[value, slope]` | Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: square root of the unit of `x`. A dual number `[f(value), f'(value) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity ; the value is 0 or less, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_SQRT({4,1}) | 2.00000000000, 0.250000000000
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `DUAL_POWF`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

- **Call:** `=ALGEBRAS.DUAL_POWF(x, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | your choice; the result uses the same unit | dual number `[value, slope]` | Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row. |
| `p` | number | 1 (no unit) | the split-complex number | Finite dimensionless real exponent. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A dual number `[value^p, p * value^(p-1) * slope]`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity ; the value is 0 or less, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_POWF({2,1},3) | 8.00000000000, 12.0000000000
```

- **Method:** Uses the power rule for the slope.

### `DUAL_ASIN`

**In plain words:** Gives the inverse sine of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_ASIN(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (`|a| < 1`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_ASIN({0.5,1}) | 0.523598775598, 1.15470053838
```

- **Method:** Uses the rule for the derivative of the inverse sine.

### `DUAL_ACOS`

**In plain words:** Gives the inverse cosine of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_ACOS(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (`|a| < 1`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_ACOS({0.5,1}) | 1.04719755120, -1.15470053838
```

- **Method:** Uses the rule for the derivative of the inverse cosine.

### `DUAL_ASINH`

**In plain words:** Gives the inverse hyperbolic sine of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_ASINH(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (any finite `a`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_ASINH({0.5,1}) | 0.481211825060, 0.894427191000
```

- **Method:** Uses the rule for the derivative of the inverse hyperbolic sine.

### `DUAL_ACOSH`

**In plain words:** Gives the inverse hyperbolic cosine of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_ACOSH(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], a > 1, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (`a > 1`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_ACOSH({2,1}) | 1.31695789692, 0.577350269190
```

- **Method:** Uses the rule for the derivative of the inverse hyperbolic cosine.

### `DUAL_ATANH`

**In plain words:** Gives the inverse hyperbolic tangent of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_ATANH(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (`|a| < 1`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_ATANH({0.5,1}) | 0.549306144334, 1.33333333333
```

- **Method:** Uses the rule for the derivative of the inverse hyperbolic tangent.

### `DUAL_EXP_M1`

**In plain words:** Gives the exponential minus 1 (`exp(a) - 1`), exact for small `a` of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_EXP_M1(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (any finite `a`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_EXP_M1({0.5,1}) | 0.648721270700, 1.64872127070
```

- **Method:** Uses the rule for the derivative of the derivative of `exp(a) - 1`, which is `exp(a)`.

### `DUAL_LN_1P`

**In plain words:** Gives the natural logarithm of 1 plus the number (`ln(1 + a)`), exact for small `a` of a number and its slope. Use it when you need the value and the derivative in one call.

- **Call:** `=ALGEBRAS.DUAL_LN_1P(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | 1 (no unit) | dual number `[value, slope]` | Finite dimensionless [a,b], a > -1, b the tangent seed. Two entries, read row by row. |

- **Result:** A row of 2 cells (it spills right). Unit: 1 (no unit). A row `[f(a), f'(a) * b]`: the value and the slope.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or `a` is outside its limit (`a > -1`). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DUAL_LN_1P({0.5,1}) | 0.405465108108, 0.666666666667
```

- **Method:** Uses the rule for the derivative of the derivative of `ln(1 + a)`, which is `1/(1 + a)`.

### `POWF`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

- **Call:** `=ALGEBRAS.POWF(sig, a, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Finite dimensionless coefficients, exactly dimension entries, read row by row. Domain of ln, including for p = 0. |
| `p` | number | 1 (no unit) | the exponent | Finite dimensionless exponent. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). `a` to the power `p`.
- **Errors:**
  - `#NUM!`: `a` or `p` is invalid ; `ln` fails for `a`, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.POWF({-1},{1,1},2) | 1.22464679915e-16; 2.00000000000
```

- **Method:** Computes `exp(p * ln(a))`.

### `SIN`

**In plain words:** Gives the sine of an algebra element. For a complex number it is the usual complex sine.

- **Call:** `=ALGEBRAS.SIN(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Finite dimensionless coefficients, exactly dimension entries, read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). The sine, an element with the same number of parts.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or the range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SIN({-1},{0,1}) | 0.00000000000; 1.17520119364
```

- **Method:** Sums the power series of the sine with the algebra product.

### `COS`

**In plain words:** Gives the cosine of an algebra element.

- **Call:** `=ALGEBRAS.COS(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Finite dimensionless coefficients, exactly dimension entries, read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). The cosine, an element with the same number of parts.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or the range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.COS({-1},{0,1}) | 1.54308063482; 0.00000000000
```

- **Method:** Sums the power series of the cosine with the algebra product.

### `SINH`

**In plain words:** Gives the hyperbolic sine of an algebra element.

- **Call:** `=ALGEBRAS.SINH(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Finite dimensionless coefficients, exactly dimension entries, read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). The hyperbolic sine, an element with the same number of parts.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or the range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SINH({-1},{0,1}) | 0.00000000000; 0.841470984808
```

- **Method:** Sums the power series of the hyperbolic sine with the algebra product.

### `COSH`

**In plain words:** Gives the hyperbolic cosine of an algebra element.

- **Call:** `=ALGEBRAS.COSH(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | 1 (no unit) | an element (list of parts) | Finite dimensionless coefficients, exactly dimension entries, read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). The hyperbolic cosine, an element with the same number of parts.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or the range has the wrong length; a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.COSH({-1},{0,1}) | 0.540302305868; 0.00000000000
```

- **Method:** Sums the power series of the hyperbolic cosine with the algebra product.

### `LEFT_MUL_MATRIX`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

- **Call:** `=ALGEBRAS.LEFT_MUL_MATRIX(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coefficients in input units, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: same as `a`. The matrix in row order.
- **Errors:**
  - `#NUM!`: `a` has the wrong length or holds NaN or infinity ; a number gets too big for the type . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.LEFT_MUL_MATRIX({-1},{1,2}) | 1.00000000000; -2.00000000000; 2.00000000000; 1.00000000000
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `RIGHT_MUL_MATRIX`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

- **Call:** `=ALGEBRAS.RIGHT_MUL_MATRIX(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coefficients in input units, exactly dimension entries, read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: same as `a`. The matrix in row order.
- **Errors:**
  - `#NUM!`: `a` has the wrong length or holds NaN or infinity ; a number gets too big for the type . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.RIGHT_MUL_MATRIX({-1},{1,2}) | 1.00000000000; -2.00000000000; 2.00000000000; 1.00000000000
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `CROSS7`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

- **Call:** `=ALGEBRAS.CROSS7(u, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Seven finite coordinates in input units and octonion basis order, read row by row. |
| `v` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Seven finite coordinates in input units and octonion basis order, read row by row. |

- **Result:** A column of 7 cells (it spills down). Unit: unit of `u` times unit of `v`. Seven numbers, the cross product.
- **Errors:**
  - `#NUM!`: `u` or `v` holds NaN or infinity ; a product or sum gets too big for the type . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.CROSS7({1,0,0,0,0,0,0},{0,1,0,0,0,0,0}) | 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

## Functions that this language does not have yet

None of the nine functions of `ricemath_algebras_exact.h` is missing in Excel. The nine functions go over the `division` call group of the JavaScript package. A list of fractions is two ranges (numerators, denominators); the result of an exact function is one column: the numerators, then the denominators.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `TWO_TERM_ZERO_DIVISORS`

**In plain words:** Lists pairs of two-term elements whose product is zero, although neither is zero. Such pairs exist in the 16-part sedenions. The first number counts all pairs.

- **Call:** `=ALGEBRAS.TWO_TERM_ZERO_DIVISORS(sig, capacity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `capacity` | number | 1 (no unit) | most pairs to list | Dimensionless integer from 0 through 2796202; zero counts only. |

- **Result:** A row of 13 cells (it spills right). Unit: 1 (no unit). One row: the total count, then each pair as six numbers `i, j, s, k, l, t`. The pair means `(e_i + s e_j)(e_k + t e_l) = 0`. Only `capacity` pairs are listed; the count covers all pairs.
- **Errors:**
  - `#NUM!`: `sig` is invalid, or `capacity` is not an integer from 0 to 2796202. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TWO_TERM_ZERO_DIVISORS({-1,-1,-1,-1},2) | 336.000000000, 1.00000000000, 10.0000000000, 1.00000000000, 4.00000000000, 15.0000000000, -1.00000000000, 1.00000000000, 10.0000000000, 1.00000000000, 5.00000000000, 14.0000000000, 1.00000000000
```

- **Method:** Tests every pair of two-term elements with the algebra product.

### `IS_ZERO_DIVISOR_PAIR`

**In plain words:** Tells you whether two non-zero elements multiply to zero.

- **Call:** `=ALGEBRAS.IS_ZERO_DIVISOR_PAIR(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coefficients in input units, exactly dimension entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coefficients in input units, exactly dimension entries, read row by row. |

- **Result:** One cell, `true` or `false`. Unit: none. `TRUE` when the product of `a` and `b` is zero and neither is zero. Otherwise `FALSE`.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, or a range has the wrong length. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_ZERO_DIVISOR_PAIR({-1,-1,-1,-1},{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,-1}) | TRUE
```

- **Method:** Multiplies the two elements and tests whether every part of the product is zero.

### `IS_COMMUTATIVE`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

- **Call:** `=ALGEBRAS.IS_COMMUTATIVE(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |

- **Result:** One cell, `true` or `false`. Unit: none. `true` or `false`.
- **Errors:**
  - `#NUM!`: it never fails. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_COMMUTATIVE({-1,-1}) | FALSE
```

- **Method:** Checks every pair of basic blocks.

### `IS_ASSOCIATIVE`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

- **Call:** `=ALGEBRAS.IS_ASSOCIATIVE(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |

- **Result:** One cell, `true` or `false`. Unit: none. `true` or `false`.
- **Errors:**
  - `#NUM!`: it never fails. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_ASSOCIATIVE({-1,-1}) | TRUE
```

- **Method:** Checks every triple of basic blocks.

### `IS_ALTERNATIVE`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

- **Call:** `=ALGEBRAS.IS_ALTERNATIVE(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |

- **Result:** One cell, `true` or `false`. Unit: none. `true` or `false`.
- **Errors:**
  - `#NUM!`: it never fails. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_ALTERNATIVE({-1,-1,-1}) | TRUE
```

- **Method:** Checks the alternative law on the basic blocks.

### `IS_FLEXIBLE`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

- **Call:** `=ALGEBRAS.IS_FLEXIBLE(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |

- **Result:** One cell, `true` or `false`. Unit: none. `true` or `false`.
- **Errors:**
  - `#NUM!`: it never fails. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_FLEXIBLE({-1,-1,-1}) | TRUE
```

- **Method:** Checks the flexible law on the basic blocks.

### `IS_COMPOSITION`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

- **Call:** `=ALGEBRAS.IS_COMPOSITION(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |

- **Result:** One cell, `true` or `false`. Unit: none. `true` or `false`.
- **Errors:**
  - `#NUM!`: it never fails. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_COMPOSITION({-1,-1,-1}) | TRUE
```

- **Method:** Checks the composition law on the basic blocks.

### `SPLIT_POLAR`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

- **Call:** `=ALGEBRAS.SPLIT_POLAR(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range of numbers | your choice; the result uses the same unit | the split-complex number | Finite [z0,z1], z0 > &#124;z1&#124;, same units. Read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: radius: unit of `z`; rapidity: 1 (no unit). `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).
- **Errors:**
  - `#NUM!`: `z` holds NaN or infinity ; `z0 <= |z1|`, or a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_POLAR({2,1}) | 1.73205080757; 0.549306144334
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `TO_NULL_BASIS`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

- **Call:** `=ALGEBRAS.TO_NULL_BASIS(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range of numbers | your choice; the result uses the same unit | the split-complex number | Two finite coefficients with the same units. Read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: same as `z`. `[z0 + z1, z0 - z1]`.
- **Errors:**
  - `#NUM!`: `z` holds NaN or infinity ; a sum gets too big for the type . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TO_NULL_BASIS({2,1}) | 3.00000000000; 1.00000000000
```

- **Method:** Adds and subtracts the two parts.

### `FROM_NULL_BASIS`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

- **Call:** `=ALGEBRAS.FROM_NULL_BASIS(p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | range of numbers | your choice; the result uses the same unit | the split-complex number | Two finite null-basis coefficients with the same units. Read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: same as `p`. `[(p0 + p1)/2, (p0 - p1)/2]`.
- **Errors:**
  - `#NUM!`: `p` holds NaN or infinity ; a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.FROM_NULL_BASIS({3,1}) | 2.00000000000; 1.00000000000
```

- **Method:** Adds and subtracts the two parts, then halves them.

### `SPLIT_SQRT`

**In plain words:** Gives the square root of a split-complex number. It also works on the boundary where the number has no inverse.

- **Call:** `=ALGEBRAS.SPLIT_SQRT(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range of numbers | your choice; the result uses the same unit | the split-complex number | Finite [z0,z1], z0 >= &#124;z1&#124;. Read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: square root of the unit of `z`. `[s0, s1]`, the root, in the square-root unit of `z`.
- **Errors:**
  - `#NUM!`: `z` is NaN or infinity, or `z0 < |z1|`. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_SQRT({2,1}) | 1.36602540378; 0.366025403784
```

- **Method:** Takes the square root of each light-like part and converts back.

### `SPLIT_SIN`

**In plain words:** Gives the sine of a split-complex number.

- **Call:** `=ALGEBRAS.SPLIT_SIN(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range of numbers | rad | the split-complex number | Two finite angles in radians. Read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). `[s0, s1]`, the sine, with no unit.
- **Errors:**
  - `#NUM!`: `z` is NaN or infinity, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_SIN({0.5,0.25}) | 0.464521359639; 0.217117400384
```

- **Method:** Uses the sine and cosine and the hyperbolic sine and cosine of the two parts.

### `SPLIT_COS`

**In plain words:** Gives the cosine of a split-complex number.

- **Call:** `=ALGEBRAS.SPLIT_COS(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range of numbers | rad | the split-complex number | Two finite angles in radians. Read row by row. |

- **Result:** A column of 2 cells (it spills down). Unit: 1 (no unit). `[c0, c1]`, the cosine, with no unit.
- **Errors:**
  - `#NUM!`: `z` is NaN or infinity, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_COS({0.5,0.25}) | 0.850300645292; -0.118611776418
```

- **Method:** Uses the sine and cosine and the hyperbolic sine and cosine of the two parts.

### `SPLIT_QUATERNION_TO_MATRIX`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

- **Call:** `=ALGEBRAS.SPLIT_QUATERNION_TO_MATRIX(q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | range of numbers | your choice; the result uses the same unit | split quaternion | Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: same as `q`. Four numbers, the matrix in row order.
- **Errors:**
  - `#NUM!`: `q` holds NaN or infinity ; a sum or difference gets too big for the type . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_QUATERNION_TO_MATRIX({1,2,3,4}) | 5.00000000000; 5.00000000000; 1.00000000000; -3.00000000000
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `SPLIT_QUATERNION_FROM_MATRIX`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

- **Call:** `=ALGEBRAS.SPLIT_QUATERNION_FROM_MATRIX(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | your choice; the result uses the same unit | 2 by 2 matrix, row by row | Four finite row-major 2 by 2 matrix entries; no prescribed units. Read row by row. |

- **Result:** A column of 4 cells (it spills down). Unit: same as `m`. The four parts of the split quaternion.
- **Errors:**
  - `#NUM!`: `m` holds NaN or infinity ; a step gives no finite number . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_QUATERNION_FROM_MATRIX({1,2,3,4}) | 2.50000000000; -0.500000000000; 2.50000000000; -1.50000000000
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `SPLIT_QUATERNION_KIND`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

- **Call:** `=ALGEBRAS.SPLIT_QUATERNION_KIND(q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | range of numbers | your choice; the result uses the same unit | split quaternion | Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row. |

- **Result:** One cell. Unit: 1 (no unit). 1, 0 or -1.
- **Errors:**
  - `#NUM!`: `q` holds NaN or infinity ; a square or a subtraction gets too big for the type . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_QUATERNION_KIND({1,2,3,4}) | -1.00000000000
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `SPLIT_FROM_POLAR`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

- **Call:** `=ALGEBRAS.SPLIT_FROM_POLAR(rho, phi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | number | your choice; the result uses the same unit | radius | Finite radius >= 0, in output units. |
| `phi` | number | 1 (no unit) | rapidity | Finite dimensionless rapidity. |

- **Result:** A column of 2 cells (it spills down). Unit: same as `rho`. `[rho*cosh(phi), rho*sinh(phi)]`.
- **Errors:**
  - `#NUM!`: `rho` is negative, or `rho` or `phi` is NaN or infinity ; `phi` is so large that the result overflows . Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each element exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.SPLIT_FROM_POLAR(2,0.5) | 2.25525193041; 1.04219061099
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `IS_HURWITZ`

**In plain words:** Test whether four doubled coordinates are a Hurwitz quaternion.

- **Call:** `=ALGEBRAS.IS_HURWITZ(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_HURWITZ({1,1,1,1}) | TRUE
```

- **Method:** Calls the library function `is_hurwitz` through the wasm module; the Excel layer does no arithmetic.

### `IS_INTEGRAL_OCTONION`

**In plain words:** Test whether eight doubled coordinates are an integral octonion of an order.

- **Call:** `=ALGEBRAS.IS_INTEGRAL_OCTONION(order, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `x` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_INTEGRAL_OCTONION(1,{2,0,0,0,0,0,0,0}) | TRUE
```

- **Method:** Calls the library function `is_integral_octonion` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_MUL`

**In plain words:** Multiply two Hurwitz quaternions.

- **Call:** `=ALGEBRAS.HURWITZ_MUL(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |
| `b` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of four doubled coordinates, in the product of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_MUL({2,0,0,0},{1,1,1,1}) | 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `hurwitz_mul` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_NORM`

**In plain words:** Compute the norm of a Hurwitz quaternion.

- **Call:** `=ALGEBRAS.HURWITZ_NORM(a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |

- **Result:** One cell with a number. Scalar whole number norm, in squared input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_NORM({1,1,1,1}) | 1.00000000000
```

- **Method:** Calls the library function `hurwitz_norm` through the wasm module; the Excel layer does no arithmetic.

### `INTEGRAL_OCTONION_MUL`

**In plain words:** Multiply two integral octonions of an order.

- **Call:** `=ALGEBRAS.INTEGRAL_OCTONION_MUL(order, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `a` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |
| `b` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of eight doubled coordinates, in the product of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.INTEGRAL_OCTONION_MUL(1,{2,0,0,0,0,0,0,0},{0,2,0,0,0,0,0,0}) | 0.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Calls the library function `integral_octonion_mul` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_NORM`

**In plain words:** Compute the norm of an integral octonion of an order.

- **Call:** `=ALGEBRAS.OCTONION_NORM(order, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `a` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |

- **Result:** One cell with a number. Scalar whole number norm, in squared input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_NORM(1,{0,2,0,0,0,0,0,0}) | 1.00000000000
```

- **Method:** Calls the library function `octonion_norm` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_COUNT`

**In plain words:** Count the Hurwitz quaternions of a norm.

- **Call:** `=ALGEBRAS.HURWITZ_COUNT(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless non-negative whole number norm. |

- **Result:** One cell with a number. Dimensionless count.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_COUNT(3) | 96.0000000000
```

- **Method:** Calls the library function `hurwitz_count` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_COUNT`

**In plain words:** Count the integral octonions of a norm.

- **Call:** `=ALGEBRAS.OCTONION_COUNT(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless non-negative whole number norm. |

- **Result:** One cell with a number. Dimensionless count.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_COUNT(2) | 2160.00000000
```

- **Method:** Calls the library function `octonion_count` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_FOR_EACH`

**In plain words:** List the Hurwitz quaternions of a norm.

- **Call:** `=ALGEBRAS.HURWITZ_FOR_EACH(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless non-negative whole number norm. |

- **Result:** A column of cells (it spills down). Column of all elements, four doubled coordinates each, in order.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_FOR_EACH(1) | 0.00000000000; 0.00000000000; 0.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -2.00000000000; 0.00000000000; 0.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -2.00000000000; 0.00000000000; 0.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -2.00000000000; 0.00000000000; 0.00000000000; ... (96 cells)
```

- **Method:** Calls the library function `hurwitz_for_each` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_FOR_EACH`

**In plain words:** List the integral octonions of an order and a norm.

- **Call:** `=ALGEBRAS.OCTONION_FOR_EACH(order, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `n` | number | see the limits | input | Dimensionless non-negative whole number norm. |

- **Result:** A column of cells (it spills down). Column of all elements, eight doubled coordinates each, in order.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_FOR_EACH(1,1) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 2.00000000000; 0.00000000000; ... (1920 cells)
```

- **Method:** Calls the library function `octonion_for_each` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_UNIT`

**In plain words:** Return a unit of the Hurwitz order.

- **Call:** `=ALGEBRAS.HURWITZ_UNIT(index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | number | see the limits | input | Dimensionless integer index, 0 through 23. |

- **Result:** A column of cells (it spills down). Column of four doubled coordinates, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_UNIT(3) | 0.00000000000; 0.00000000000; -2.00000000000; 0.00000000000
```

- **Method:** Calls the library function `hurwitz_unit` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_UNIT`

**In plain words:** Return a unit of the integral octonions of an order.

- **Call:** `=ALGEBRAS.OCTONION_UNIT(order, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `index` | number | see the limits | input | Dimensionless integer index, 0 through 239. |

- **Result:** A column of cells (it spills down). Column of eight doubled coordinates, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_UNIT(1,5) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -2.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Calls the library function `octonion_unit` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_NEAREST`

**In plain words:** Find the Hurwitz quaternion nearest to a point.

- **Call:** `=ALGEBRAS.HURWITZ_NEAREST(p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | range of numbers | see the limits | input | Four finite coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of four doubled coordinates, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_NEAREST({0.3,0.4,0.9,1.2}) | 0.00000000000; 0.00000000000; 2.00000000000; 2.00000000000
```

- **Method:** Calls the library function `hurwitz_nearest` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_NEAREST_EXACT`

**In plain words:** Find the Hurwitz quaternion nearest to a rational point.

- **Call:** `=ALGEBRAS.HURWITZ_NEAREST_EXACT(num, den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | range of numbers | see the limits | input | Four whole numerators, read row by row. |
| `den` | range of numbers | see the limits | input | Four positive whole denominators, read row by row. |

- **Result:** A column of cells (it spills down). Column of four doubled coordinates, in the units of num over den.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_NEAREST_EXACT({1,2,3,4},{3,3,5,7}) | 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `hurwitz_nearest_exact` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_NEAREST`

**In plain words:** Find the integral octonion of an order nearest to a point.

- **Call:** `=ALGEBRAS.OCTONION_NEAREST(order, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `p` | range of numbers | see the limits | input | Eight finite coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of eight doubled coordinates, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_NEAREST(1,{0.3,0.4,0.9,1.2,0.1,0.2,0.7,0.8}) | 1.00000000000; 1.00000000000; 2.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `octonion_nearest` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_NEAREST_EXACT`

**In plain words:** Find the integral octonion of an order nearest to a rational point.

- **Call:** `=ALGEBRAS.OCTONION_NEAREST_EXACT(order, num, den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `num` | range of numbers | see the limits | input | Eight whole numerators, read row by row. |
| `den` | range of numbers | see the limits | input | Eight positive whole denominators, read row by row. |

- **Result:** A column of cells (it spills down). Column of eight doubled coordinates, in the units of num over den.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_NEAREST_EXACT(1,{1,1,1,1,1,1,1,1},{3,3,3,3,3,3,3,3}) | 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `octonion_nearest_exact` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_DIV_REM_RIGHT`

**In plain words:** Divide Hurwitz quaternions with remainder, a = q b + r.

- **Call:** `=ALGEBRAS.HURWITZ_DIV_REM_RIGHT(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |
| `b` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of eight doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_DIV_REM_RIGHT({9,5,3,7},{2,2,0,0}) | 8.00000000000; -2.00000000000; -2.00000000000; 6.00000000000; -1.00000000000; -1.00000000000; -1.00000000000; -1.00000000000
```

- **Method:** Calls the library function `hurwitz_div_rem_right` through the wasm module; the Excel layer does no arithmetic.

### `HURWITZ_DIV_REM_LEFT`

**In plain words:** Divide Hurwitz quaternions with remainder, a = b q + r.

- **Call:** `=ALGEBRAS.HURWITZ_DIV_REM_LEFT(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |
| `b` | range of numbers | see the limits | input | Four whole numbers, the doubled coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of eight doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.HURWITZ_DIV_REM_LEFT({9,5,3,7},{2,2,0,0}) | 8.00000000000; -2.00000000000; 6.00000000000; 2.00000000000; -1.00000000000; -1.00000000000; -1.00000000000; -1.00000000000
```

- **Method:** Calls the library function `hurwitz_div_rem_left` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_DIV_REM_RIGHT`

**In plain words:** Divide integral octonions of an order with remainder, a = q b + r.

- **Call:** `=ALGEBRAS.OCTONION_DIV_REM_RIGHT(order, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `a` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |
| `b` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of sixteen doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_DIV_REM_RIGHT(1,{9,5,3,7,1,1,1,1},{0,2,0,0,0,0,0,0}) | 5.00000000000; -9.00000000000; -7.00000000000; 3.00000000000; -1.00000000000; 1.00000000000; 1.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Calls the library function `octonion_div_rem_right` through the wasm module; the Excel layer does no arithmetic.

### `OCTONION_DIV_REM_LEFT`

**In plain words:** Divide integral octonions of an order with remainder, a = b q + r.

- **Call:** `=ALGEBRAS.OCTONION_DIV_REM_LEFT(order, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | number | see the limits | input | Dimensionless integer order, 1 through 7. |
| `a` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |
| `b` | range of numbers | see the limits | input | Eight whole numbers, the doubled coordinates, read row by row. |

- **Result:** A column of cells (it spills down). Column of sixteen doubled coordinates: quotient q, then remainder r. Norm of r is at most half the norm of b.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.OCTONION_DIV_REM_LEFT(1,{9,5,3,7,1,1,1,1},{0,2,0,0,0,0,0,0}) | 5.00000000000; -9.00000000000; 7.00000000000; -3.00000000000; 1.00000000000; -1.00000000000; -1.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Calls the library function `octonion_div_rem_left` through the wasm module; the Excel layer does no arithmetic.

### `ZERO_DIVISOR_WORK_LEN`

**In plain words:** Return the length of the work array of the zero-divisor routines.

- **Call:** `=ALGEBRAS.ZERO_DIVISOR_WORK_LEN(levels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | number | see the limits | input | Dimensionless integer number of doublings. 0 through 6. |

- **Result:** One cell with a number. Dimensionless scalar, 4 to the power levels.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ZERO_DIVISOR_WORK_LEN(4) | 256.000000000
```

- **Method:** Calls the library function `zero_divisor_work_len` through the wasm module; the Excel layer does no arithmetic.

### `IS_ZERO_DIVISOR_IN`

**In plain words:** Test whether a whole-number element is a zero divisor.

- **Call:** `=ALGEBRAS.IS_ZERO_DIVISOR_IN(sig, side, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `side` | number | see the limits | input | Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0). |
| `v` | range of numbers | see the limits | input | Whole coordinates, exactly dimension entries, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE; the zero element gives FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_ZERO_DIVISOR_IN({-1,-1,-1,-1},0,{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}) | TRUE
```

- **Method:** Calls the library function `is_zero_divisor_in` through the wasm module; the Excel layer does no arithmetic.

### `IS_ZERO_DIVISOR_FLOAT_IN`

**In plain words:** Test whether a finite element is a zero divisor.

- **Call:** `=ALGEBRAS.IS_ZERO_DIVISOR_FLOAT_IN(sig, side, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `side` | number | see the limits | input | Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0). |
| `v` | range of numbers | see the limits | input | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** One cell with a number. Dimensionless scalar: 1 zero divisor, 0 not, 2 undecided.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_ZERO_DIVISOR_FLOAT_IN({-1,-1,-1,-1},0,{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}) | 1.00000000000
```

- **Method:** Calls the library function `is_zero_divisor_float_in` through the wasm module; the Excel layer does no arithmetic.

### `ANNIHILATOR_IN`

**In plain words:** Compute the annihilator basis of a whole-number element.

- **Call:** `=ALGEBRAS.ANNIHILATOR_IN(sig, side, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `side` | number | see the limits | input | Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0). |
| `v` | range of numbers | see the limits | input | Whole coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of cells (it spills down). Column: the count k of basis vectors (dimensionless), then the k vectors one after the other, dimension entries each, in reciprocal input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ANNIHILATOR_IN({-1,-1,-1,-1},0,{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}) | 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 16.0000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 16.0000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -16.0000000000; ... (65 cells)
```

- **Method:** Calls the library function `annihilator_in` through the wasm module; the Excel layer does no arithmetic.

### `ANNIHILATOR_FLOAT_IN`

**In plain words:** Compute the orthonormal annihilator basis of a finite element.

- **Call:** `=ALGEBRAS.ANNIHILATOR_FLOAT_IN(sig, side, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `side` | number | see the limits | input | Dimensionless side: 0 for left (v w = 0), 1 for right (w v = 0). |
| `v` | range of numbers | see the limits | input | Finite coordinates, exactly dimension entries, read row by row. |

- **Result:** A column of cells (it spills down). Column: the count k of basis vectors, then the k vectors one after the other, dimension entries each, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ANNIHILATOR_FLOAT_IN({-1,-1,-1,-1},1,{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}) | 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.707106781187; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.707106781187; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -0.707106781187; ... (65 cells)
```

- **Method:** Calls the library function `annihilator_float_in` through the wasm module; the Excel layer does no arithmetic.

### `TWO_TERM_ZERO_DIVISOR_COUNT`

**In plain words:** Count the two-term zero divisors of an algebra.

- **Call:** `=ALGEBRAS.TWO_TERM_ZERO_DIVISOR_COUNT(levels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | number | see the limits | input | Dimensionless integer number of doublings. 1 through 6. |

- **Result:** A column of cells (it spills down). Column [elements, planes], dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TWO_TERM_ZERO_DIVISOR_COUNT(4) | 84.0000000000; 42.0000000000
```

- **Method:** Calls the library function `two_term_zero_divisor_count` through the wasm module; the Excel layer does no arithmetic.

### `TWO_TERM_ZERO_DIVISOR_PLANES`

**In plain words:** List the planes of two-term zero divisors of an algebra.

- **Call:** `=ALGEBRAS.TWO_TERM_ZERO_DIVISOR_PLANES(levels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | number | see the limits | input | Dimensionless integer number of doublings. 1 through 6. |

- **Result:** A column of cells (it spills down). Column: the count k of planes, then two indices per plane, counted from 0, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TWO_TERM_ZERO_DIVISOR_PLANES(4) | 42.0000000000; 1.00000000000; 10.0000000000; 1.00000000000; 11.0000000000; 1.00000000000; 12.0000000000; 1.00000000000; 13.0000000000; 1.00000000000; 14.0000000000; 1.00000000000; 15.0000000000; 2.00000000000; 9.00000000000; 2.00000000000; 11.0000000000; 2.00000000000; 12.0000000000; 2.00000000000; 13.0000000000; 2.00000000000; 14.0000000000; 2.00000000000; ... (85 cells)
```

- **Method:** Calls the library function `two_term_zero_divisor_planes` through the wasm module; the Excel layer does no arithmetic.

### `ANNIHILATOR_ANGLES`

**In plain words:** Compute the annihilator angles of two sedenion zero divisors.

- **Call:** `=ALGEBRAS.ANNIHILATOR_ANGLES(v, u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | range of numbers | see the limits | input | Sixteen finite coordinates of a sedenion zero divisor, read row by row. |
| `u` | range of numbers | see the limits | input | Sixteen finite coordinates of a sedenion zero divisor, read row by row. |

- **Result:** A column of cells (it spills down). Column of four angles from smallest to largest, in radians.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ANNIHILATOR_ANGLES({0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0},{0,1,0,0,0,0,0,0,0,0,-1,0,0,0,0,0}) | 1.57079632679; 1.57079632679; 1.57079632679; 1.57079632679
```

- **Method:** Calls the library function `annihilator_angles` through the wasm module; the Excel layer does no arithmetic.

### `ZERO_DIVISOR_FROM_OCTONIONS`

**In plain words:** Build a sedenion zero divisor from two octonions.

- **Call:** `=ALGEBRAS.ZERO_DIVISOR_FROM_OCTONIONS(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Seven coefficients e1 to e7 of unit length, read row by row. |
| `b` | range of numbers | see the limits | input | Seven coefficients e1 to e7 of unit length, orthogonal to a, read row by row. |

- **Result:** A column of cells (it spills down). Column of sixteen dimensionless sedenion coefficients.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ZERO_DIVISOR_FROM_OCTONIONS({1,0,0,0,0,0,0},{0,1,0,0,0,0,0}) | 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Calls the library function `zero_divisor_from_octonions` through the wasm module; the Excel layer does no arithmetic.

### `DERIVATION_MATRIX`

**In plain words:** Compute the derivation matrix of two octonions.

- **Call:** `=ALGEBRAS.DERIVATION_MATRIX(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Eight finite coefficients e0 to e7, read row by row. |
| `b` | range of numbers | see the limits | input | Eight finite coefficients e0 to e7, read row by row. |

- **Result:** A column of cells (it spills down). Column of 64 entries of an 8 by 8 matrix, row by row, in the product of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DERIVATION_MATRIX({0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (64 cells)
```

- **Method:** Calls the library function `derivation_matrix` through the wasm module; the Excel layer does no arithmetic.

### `IS_DERIVATION`

**In plain words:** Test whether a matrix is a derivation of the octonions.

- **Call:** `=ALGEBRAS.IS_DERIVATION(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | see the limits | input | Sixty-four finite entries of an 8 by 8 matrix, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_DERIVATION({0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0}) | TRUE
```

- **Method:** Calls the library function `is_derivation` through the wasm module; the Excel layer does no arithmetic.

### `IS_AUTOMORPHISM`

**In plain words:** Test whether a matrix is an automorphism of the octonions.

- **Call:** `=ALGEBRAS.IS_AUTOMORPHISM(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | see the limits | input | Sixty-four finite entries of an 8 by 8 matrix, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_AUTOMORPHISM({1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1}) | TRUE
```

- **Method:** Calls the library function `is_automorphism` through the wasm module; the Excel layer does no arithmetic.

### `DERIVATION_BASIS`

**In plain words:** Return the basis of the derivations of the octonions.

- **Call:** `=ALGEBRAS.DERIVATION_BASIS()`
- **Inputs:**

This function has no inputs.

- **Result:** A column of cells (it spills down). Column of 14 matrices of 64 entries, row by row, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DERIVATION_BASIS() | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (896 cells)
```

- **Method:** Calls the library function `derivation_basis` through the wasm module; the Excel layer does no arithmetic.

### `AUTOMORPHISM_FROM_TRIPLE`

**In plain words:** Build an automorphism from a triple of octonions.

- **Call:** `=ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE(u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Twenty-four finite coefficients: three octonions of eight, read row by row. |

- **Result:** A column of cells (it spills down). Column of 64 entries of an 8 by 8 matrix, row by row, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE({0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,1,0,0,0}) | 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (64 cells)
```

- **Method:** Calls the library function `automorphism_from_triple` through the wasm module; the Excel layer does no arithmetic.

### `TRIALITY_MATRICES`

**In plain words:** Compute the three triality matrices of an octonion.

- **Call:** `=ALGEBRAS.TRIALITY_MATRICES(u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Eight finite coefficients e0 to e7, read row by row. |

- **Result:** A column of cells (it spills down). Column of 3 matrices of 64 entries, row by row, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TRIALITY_MATRICES({0,1,0,0,0,0,0,0}) | 0.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (192 cells)
```

- **Method:** Calls the library function `triality_matrices` through the wasm module; the Excel layer does no arithmetic.

### `TRIALITY_IDENTITY_HOLDS`

**In plain words:** Test the triality identity for three octonions.

- **Call:** `=ALGEBRAS.TRIALITY_IDENTITY_HOLDS(u, x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Eight finite coefficients e0 to e7, read row by row. |
| `x` | range of numbers | see the limits | input | Eight finite coefficients e0 to e7, read row by row. |
| `y` | range of numbers | see the limits | input | Eight finite coefficients e0 to e7, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TRIALITY_IDENTITY_HOLDS({0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0}) | TRUE
```

- **Method:** Calls the library function `triality_identity_holds` through the wasm module; the Excel layer does no arithmetic.

### `DERIVATION_MATRIX_I64`

**In plain words:** Compute the derivation matrix of two whole-number octonions.

- **Call:** `=ALGEBRAS.DERIVATION_MATRIX_I64(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers | see the limits | input | Eight whole numbers e0 to e7, read row by row. |
| `b` | range of numbers | see the limits | input | Eight whole numbers e0 to e7, read row by row. |

- **Result:** A column of cells (it spills down). Column of 64 entries of an 8 by 8 matrix, row by row, in the product of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DERIVATION_MATRIX_I64({0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (64 cells)
```

- **Method:** Calls the library function `derivation_matrix_i64` through the wasm module; the Excel layer does no arithmetic.

### `IS_DERIVATION_I64`

**In plain words:** Test whether a whole-number matrix is a derivation.

- **Call:** `=ALGEBRAS.IS_DERIVATION_I64(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | see the limits | input | Sixty-four whole numbers of an 8 by 8 matrix, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_DERIVATION_I64({0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0}) | TRUE
```

- **Method:** Calls the library function `is_derivation_i64` through the wasm module; the Excel layer does no arithmetic.

### `IS_AUTOMORPHISM_I64`

**In plain words:** Test whether a whole-number matrix is an automorphism.

- **Call:** `=ALGEBRAS.IS_AUTOMORPHISM_I64(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | see the limits | input | Sixty-four whole numbers of an 8 by 8 matrix, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.IS_AUTOMORPHISM_I64({1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1}) | TRUE
```

- **Method:** Calls the library function `is_automorphism_i64` through the wasm module; the Excel layer does no arithmetic.

### `DERIVATION_BASIS_I64`

**In plain words:** Return the whole-number basis of the derivations of the octonions.

- **Call:** `=ALGEBRAS.DERIVATION_BASIS_I64()`
- **Inputs:**

This function has no inputs.

- **Result:** A column of cells (it spills down). Column of 14 matrices of 64 entries, row by row, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DERIVATION_BASIS_I64() | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (896 cells)
```

- **Method:** Calls the library function `derivation_basis_i64` through the wasm module; the Excel layer does no arithmetic.

### `AUTOMORPHISM_FROM_TRIPLE_I64`

**In plain words:** Build an automorphism from a triple of whole-number octonions.

- **Call:** `=ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_I64(u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Twenty-four whole numbers: three octonions of eight, read row by row. |

- **Result:** A column of cells (it spills down). Column of 64 entries of an 8 by 8 matrix, row by row, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_I64({0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,1,0,0,0}) | 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (64 cells)
```

- **Method:** Calls the library function `automorphism_from_triple_i64` through the wasm module; the Excel layer does no arithmetic.

### `TRIALITY_MATRICES_I64`

**In plain words:** Compute the triality matrices of a whole-number octonion.

- **Call:** `=ALGEBRAS.TRIALITY_MATRICES_I64(u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Eight whole numbers e0 to e7, read row by row. |

- **Result:** A column of cells (it spills down). Column of 3 matrices of 64 entries, row by row, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TRIALITY_MATRICES_I64({0,1,0,0,0,0,0,0}) | 0.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (192 cells)
```

- **Method:** Calls the library function `triality_matrices_i64` through the wasm module; the Excel layer does no arithmetic.

### `TRIALITY_IDENTITY_HOLDS_I64`

**In plain words:** Test the triality identity for three whole-number octonions.

- **Call:** `=ALGEBRAS.TRIALITY_IDENTITY_HOLDS_I64(u, x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Eight whole numbers e0 to e7, read row by row. |
| `x` | range of numbers | see the limits | input | Eight whole numbers e0 to e7, read row by row. |
| `y` | range of numbers | see the limits | input | Eight whole numbers e0 to e7, read row by row. |

- **Result:** One cell, `TRUE` or `FALSE`. Dimensionless TRUE or FALSE.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TRIALITY_IDENTITY_HOLDS_I64({0,1,0,0,0,0,0,0},{0,0,1,0,0,0,0,0},{0,0,0,0,1,0,0,0}) | TRUE
```

- **Method:** Calls the library function `triality_identity_holds_i64` through the wasm module; the Excel layer does no arithmetic.

### `DERIVATION_DEFECT`

**In plain words:** Measure how far a matrix is from a derivation.

- **Call:** `=ALGEBRAS.DERIVATION_DEFECT(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | see the limits | input | Sixty-four finite entries of an 8 by 8 matrix, read row by row. |

- **Result:** One cell with a number. Scalar, 0 for a derivation, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DERIVATION_DEFECT({1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1}) | 1.00000000000
```

- **Method:** Calls the library function `derivation_defect` through the wasm module; the Excel layer does no arithmetic.

### `AUTOMORPHISM_DEFECT`

**In plain words:** Measure how far a matrix is from an automorphism.

- **Call:** `=ALGEBRAS.AUTOMORPHISM_DEFECT(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | see the limits | input | Sixty-four finite entries of an 8 by 8 matrix, read row by row. |

- **Result:** One cell with a number. Scalar, 0 for an automorphism, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.AUTOMORPHISM_DEFECT({1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1}) | 0.00000000000
```

- **Method:** Calls the library function `automorphism_defect` through the wasm module; the Excel layer does no arithmetic.

### `AUTOMORPHISM_FROM_TRIPLE_FLOAT`

**In plain words:** Build an automorphism from a triple of finite octonions with a tolerance.

- **Call:** `=ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_FLOAT(u, tol)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | range of numbers | see the limits | input | Twenty-four finite coefficients: three octonions of eight, read row by row. |
| `tol` | number | see the limits | input | Finite non-negative tolerance of the checks, in input units. |

- **Result:** A column of cells (it spills down). Column of 64 entries of an 8 by 8 matrix, row by row, dimensionless.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.AUTOMORPHISM_FROM_TRIPLE_FLOAT({0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,1,0,0,0},1e-12) | 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (64 cells)
```

- **Method:** Calls the library function `automorphism_from_triple_float` through the wasm module; the Excel layer does no arithmetic.

### `EXP_DERIVATION`

**In plain words:** Exponentiate a derivation of the octonions.

- **Call:** `=ALGEBRAS.EXP_DERIVATION(d)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | range of numbers | see the limits | input | Sixty-four finite entries of an 8 by 8 matrix, read row by row. |

- **Result:** A column of cells (it spills down). Column of 64 entries of the automorphism, then the scalar defect, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.EXP_DERIVATION({0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0}) | 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; ... (65 cells)
```

- **Method:** Calls the library function `exp_derivation` through the wasm module; the Excel layer does no arithmetic.

### `CHECK_EXPRESSION`

**In plain words:** Check an expression and give the stack size that it needs.

- **Call:** `=ALGEBRAS.CHECK_EXPRESSION(inputCount, steps)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputCount` | number | see the limits | input | Dimensionless whole number of inputs of the expression. |
| `steps` | range of numbers | see the limits | input | Whole numbers, one per step, read row by row: k from 0 is input k, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 inverse. |

- **Result:** One cell with a number. Scalar whole number of elements of stack that evaluation needs.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.CHECK_EXPRESSION(2,{0,1,-1}) | 2.00000000000
```

- **Method:** Calls the library function `check_expression` through the wasm module; the Excel layer does no arithmetic.

### `LEFT_BRACKETING`

**In plain words:** Write the steps of the product of n factors, bracketed from the left.

- **Call:** `=ALGEBRAS.LEFT_BRACKETING(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless whole number of factors, 1 or more. |

- **Result:** A column of cells (it spills down). Column of 2n-1 step numbers (see CHECK_EXPRESSION).
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.LEFT_BRACKETING(4) | 0.00000000000; 1.00000000000; -1.00000000000; 2.00000000000; -1.00000000000; 3.00000000000; -1.00000000000
```

- **Method:** Calls the library function `left_bracketing` through the wasm module; the Excel layer does no arithmetic.

### `RIGHT_BRACKETING`

**In plain words:** Write the steps of the product of n factors, bracketed from the right.

- **Call:** `=ALGEBRAS.RIGHT_BRACKETING(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless whole number of factors, 1 or more. |

- **Result:** A column of cells (it spills down). Column of 2n-1 step numbers (see CHECK_EXPRESSION).
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.RIGHT_BRACKETING(4) | 0.00000000000; 1.00000000000; 2.00000000000; 3.00000000000; -1.00000000000; -1.00000000000; -1.00000000000
```

- **Method:** Calls the library function `right_bracketing` through the wasm module; the Excel layer does no arithmetic.

### `BALANCED_BRACKETING`

**In plain words:** Write the steps of the product of n factors, bracketed in halves.

- **Call:** `=ALGEBRAS.BALANCED_BRACKETING(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless whole number of factors, 1 or more. |

- **Result:** A column of cells (it spills down). Column of 2n-1 step numbers (see CHECK_EXPRESSION).
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.BALANCED_BRACKETING(4) | 0.00000000000; 1.00000000000; -1.00000000000; 2.00000000000; 3.00000000000; -1.00000000000; -1.00000000000
```

- **Method:** Calls the library function `balanced_bracketing` through the wasm module; the Excel layer does no arithmetic.

### `BRACKETING_COUNT`

**In plain words:** Count the ways to put brackets on n factors.

- **Call:** `=ALGEBRAS.BRACKETING_COUNT(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | see the limits | input | Dimensionless whole number of factors, 1 or more. |

- **Result:** One cell with a number. Scalar whole number, the Catalan number C(n-1), at most 2^53.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.BRACKETING_COUNT(5) | 14.0000000000
```

- **Method:** Calls the library function `bracketing_count` through the wasm module; the Excel layer does no arithmetic.

### `NEXT_BRACKETING`

**In plain words:** Give the bracketing that follows a bracketing in the documented order.

- **Call:** `=ALGEBRAS.NEXT_BRACKETING(word)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `word` | range of numbers | see the limits | input | Whole numbers of a bracketing, one per step, read row by row: k from 0 is input k, -1 is multiply. |

- **Result:** A column of cells (it spills down). Column: 1 and then the next word, or 0 and then the same word for the last bracketing.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.NEXT_BRACKETING({0,1,-1,2,-1}) | 0.00000000000; 0.00000000000; 1.00000000000; -1.00000000000; 2.00000000000; -1.00000000000
```

- **Method:** Calls the library function `next_bracketing` through the wasm module; the Excel layer does no arithmetic.

### `CONJ_INTERVAL`

**In plain words:** Conjugate an element with interval coefficients.

- **Call:** `=ALGEBRAS.CONJ_INTERVAL(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `a` | range of numbers | see the limits | input | Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units. |

- **Result:** A column of cells (it spills down). Column of lower and upper ends, in input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.CONJ_INTERVAL({-1,-1},{1,1,2,2,-1,-1,0.5,0.5}) | 1.00000000000; 1.00000000000; -2.00000000000; -2.00000000000; 1.00000000000; 1.00000000000; -0.500000000000; -0.500000000000
```

- **Method:** Calls the library function `conj_interval` through the wasm module; the Excel layer does no arithmetic.

### `ASSOCIATOR_INTERVAL`

**In plain words:** Bound the associator of three elements with interval coefficients.

- **Call:** `=ALGEBRAS.ASSOCIATOR_INTERVAL(sig, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `a` | range of numbers | see the limits | input | Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units. |
| `b` | range of numbers | see the limits | input | Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units. |
| `c` | range of numbers | see the limits | input | Lower and upper end of each coefficient, 2 times the dimension numbers, read row by row, in input units. |

- **Result:** A column of cells (it spills down). Column of lower and upper ends, in the product of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ASSOCIATOR_INTERVAL({-1,-1},{1,1,2,2,-1,-1,0.5,0.5},{0,0,1,1,2,2,-1,-1},{2,2,-1,-1,1,1,1,1}) | 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Calls the library function `associator_interval` through the wasm module; the Excel layer does no arithmetic.

### `EVALUATE_INTERVAL`

**In plain words:** Evaluate an expression on elements with interval coefficients.

- **Call:** `=ALGEBRAS.EVALUATE_INTERVAL(sig, steps, inputCount, inputs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `steps` | range of numbers | see the limits | input | Whole numbers, one per step, read row by row: k from 0 is input k, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 inverse. |
| `inputCount` | number | see the limits | input | Dimensionless whole number of inputs of the expression. |
| `inputs` | range of numbers | see the limits | input | Lower and upper end of each coefficient of each input, one input after the other, read row by row, in input units. |

- **Result:** A column of cells (it spills down). Column of lower and upper ends, in the units of the expression.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.EVALUATE_INTERVAL({-1,-1},{0,1,-1,2,-1},3,{1,1,2,2,-1,-1,0.5,0.5,0,0,1,1,2,2,-1,-1,2,2,-1,-1,1,1,1,1}) | -6.50000000000; -6.50000000000; 2.00000000000; 2.00000000000; 4.50000000000; 4.50000000000; 14.0000000000; 14.0000000000
```

- **Method:** Calls the library function `evaluate_interval` through the wasm module; the Excel layer does no arithmetic.

### `PRODUCT_ALL_ORDERS_INTERVAL`

**In plain words:** Bound the product of factors in every bracketing.

- **Call:** `=ALGEBRAS.PRODUCT_ALL_ORDERS_INTERVAL(sig, count, factors)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas, -1, 0 or 1, at most six, read row by row. |
| `count` | number | see the limits | input | Dimensionless whole number of factors, 1 or more. |
| `factors` | range of numbers | see the limits | input | Lower and upper end of each coefficient of each factor, one factor after the other, read row by row, in input units. |

- **Result:** A column of cells (it spills down). Column of lower and upper ends, in the product of the factor units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.PRODUCT_ALL_ORDERS_INTERVAL({-1,-1},3,{1,1,2,2,-1,-1,0.5,0.5,0,0,1,1,2,2,-1,-1,2,2,-1,-1,1,1,1,1}) | -6.50000000000; -6.50000000000; 2.00000000000; 2.00000000000; 4.50000000000; 4.50000000000; 14.0000000000; 14.0000000000
```

- **Method:** Calls the library function `product_all_orders_interval` through the wasm module; the Excel layer does no arithmetic.

### `LARGE_MUL`

**In plain words:** Multiplies two elements with 2 to 4096 parts. It uses the direct sum for 4 parts or fewer and the fast method for more.

- **Call:** `=ALGEBRAS.LARGE_MUL(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, same length as a, read row by row. |

- **Result:** A column of N cells (it spills down), one for each part. Unit: product of the two input units. The product, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_MUL({-1,-1},{1,2,3,4},{5,6,7,8}) | -60.0000000000; 12.0000000000; 30.0000000000; 24.0000000000
```

- **Method:** Uses the fast method of the Rust function `mul_large`.

### `LARGE_MUL_FAST`

**In plain words:** Multiplies two elements with 2 to 4096 parts. It always uses the fast method, with about N log N multiplications.

- **Call:** `=ALGEBRAS.LARGE_MUL_FAST(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, same length as a, read row by row. |

- **Result:** A column of N cells (it spills down), one for each part. Unit: product of the two input units. The product, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_MUL_FAST({-1,-1},{1,2,3,4},{5,6,7,8}) | -60.0000000000; 12.0000000000; 30.0000000000; 24.0000000000
```

- **Method:** Uses the Rust function `mul_large_fast`.

### `LARGE_MUL_DIRECT`

**In plain words:** Multiplies two elements with 2 to 4096 parts with the direct sum of N times N terms.

- **Call:** `=ALGEBRAS.LARGE_MUL_DIRECT(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. |
| `b` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, same length as a, read row by row. |

- **Result:** A column of N cells (it spills down), one for each part. Unit: product of the two input units. The product, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_MUL_DIRECT({-1,-1},{1,2,3,4},{5,6,7,8}) | -60.0000000000; 12.0000000000; 30.0000000000; 24.0000000000
```

- **Method:** Uses the Rust function `mul_large_direct`.

### `LARGE_CONJ`

**In plain words:** Gives the conjugate of an element with 2 to 4096 parts.

- **Call:** `=ALGEBRAS.LARGE_CONJ(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. |

- **Result:** A column of N cells (it spills down), one for each part. Unit: same as the input. The conjugate, one number for each part.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_CONJ({-1,-1},{1,2,3,4}) | 1.00000000000; -2.00000000000; -3.00000000000; -4.00000000000
```

- **Method:** Uses the Rust function `conj_large`.

### `LARGE_NORM`

**In plain words:** Gives the quadratic norm of an element with 2 to 4096 parts. It can be negative or zero.

- **Call:** `=ALGEBRAS.LARGE_NORM(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row; or the text standard (all -1), in one cell. |
| `a` | range of numbers | your choice; the result uses the same unit | an element (list of parts) | Finite coordinates, a power of 2 from 2 to 4096 entries, read row by row. |

- **Result:** One cell. Unit: squared input unit. One number.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_NORM({-1,-1},{1,2,3,4}) | 30.0000000000
```

- **Method:** Uses the Rust function `norm_large`.

### `LARGE_WORK_LEN`

**In plain words:** Gives the number of values of the work space for a product of n parts. It gives 0 when n is not a power of 2 from 2 to 4096.

- **Call:** `=ALGEBRAS.LARGE_WORK_LEN(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | 1 (no unit) | the number of parts | Dimensionless, a power of 2 from 2 to 4096. |

- **Result:** One cell. Unit: 1 (no unit). One number.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_WORK_LEN(8) | 40.0000000000
```

- **Method:** Uses the Rust function `large_work_len`.

### `LARGE_FAST_MULT_COUNT`

**In plain words:** Counts the real multiplications of the fast product for the given gammas.

- **Call:** `=ALGEBRAS.LARGE_FAST_MULT_COUNT(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row. |

- **Result:** One cell. Unit: 1 (no unit). One number.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_FAST_MULT_COUNT({-1,-1,-1}) | 58.0000000000
```

- **Method:** Uses the Rust function `large_fast_multiplication_count`.

### `LARGE_MULT_COUNT`

**In plain words:** Counts the real multiplications of the product that LARGE_MUL does.

- **Call:** `=ALGEBRAS.LARGE_MULT_COUNT(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | 1 (no unit) | the algebra: its gammas | Dimensionless gammas, -1 or 1, level 1 first, read row by row. |

- **Result:** One cell. Unit: 1 (no unit). One number.
- **Errors:**
  - `#NUM!`: an input is NaN or infinity, a gamma is not -1 or 1, a length is not a power of 2 from 2 to 4096, or a step gives no finite number. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: the two elements have different lengths. Give each element the same number of cells.
- **Example:**

```text
=ALGEBRAS.LARGE_MULT_COUNT({-1,-1,-1}) | 58.0000000000
```

- **Method:** Uses the Rust function `large_multiplication_count`.

### `ROTATION_FROM_MATRIX`

**In plain words:** Reads a 3 by 3 rotation matrix back as a unit quaternion. The matrix must be a proper rotation.

- **Call:** `=ALGEBRAS.ROTATION_FROM_MATRIX(matrix)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `matrix` | range of numbers | see the limits | input | Nine finite entries of a proper rotation matrix, read row by row; dimensionless. |

- **Result:** A column of 4 cells (it spills down). The unit quaternion [w,x,y,z].
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ROTATION_FROM_MATRIX({1,0,0,0,1,0,0,0,1}) | 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Takes the largest of four squared quaternion parts and finds the other parts from the matrix cells. It does not correct a bad matrix. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `TO_AXIS_ANGLE`

**In plain words:** Gives the axis and the angle of a rotation quaternion.

- **Call:** `=ALGEBRAS.TO_AXIS_ANGLE(q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | range of numbers | see the limits | input | Four finite coefficients [w,x,y,z], not all zero; dimensionless. |

- **Result:** A column of 4 cells (it spills down). The unit axis [x,y,z], then the angle in radians.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TO_AXIS_ANGLE({0.5,0.5,0.5,0.5}) | 0.577350269190; 0.577350269190; 0.577350269190; 2.09439510239
```

- **Method:** The angle is 2 atan2(|v|, w), with v the vector part and w not negative. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `FROM_ROTATION_VECTOR`

**In plain words:** Turns a rotation vector into a unit quaternion. The direction of the vector is the axis. Its length is the angle in radians.

- **Call:** `=ALGEBRAS.FROM_ROTATION_VECTOR(vector)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vector` | range of numbers | see the limits | input | Three finite entries: the direction is the axis, the length is the angle in radians. |

- **Result:** A column of 4 cells (it spills down). The unit quaternion [w,x,y,z].
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.FROM_ROTATION_VECTOR({0,0,1}) | 0.877582561890; 0.00000000000; 0.00000000000; 0.479425538604
```

- **Method:** For a very small length it uses a first-order form. Other lengths use the axis and the angle. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `TO_ROTATION_VECTOR`

**In plain words:** Gives the rotation vector of a quaternion: the axis times the angle in radians. The length is at most pi.

- **Call:** `=ALGEBRAS.TO_ROTATION_VECTOR(q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | range of numbers | see the limits | input | Four finite coefficients [w,x,y,z], not all zero; dimensionless. |

- **Result:** A column of 3 cells (it spills down). The vector in radians.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TO_ROTATION_VECTOR({0.5,0.5,0.5,0.5}) | 1.20919957616; 1.20919957616; 1.20919957616
```

- **Method:** Uses the axis and the angle of TO_AXIS_ANGLE and multiplies them. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `FROM_EULER`

**In plain words:** Builds a unit quaternion from three Euler angles about fixed axes. The angles turn in the order of the letters of the order.

- **Call:** `=ALGEBRAS.FROM_EULER(angles, order)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angles` | range of numbers | see the limits | input | Three finite angles in radians, applied in the order of the letters. |
| `order` | number | see the limits | input | Whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz. |

- **Result:** A column of 4 cells (it spills down). The unit quaternion [w,x,y,z].
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.FROM_EULER({0.3,0.7,-1.2},0) | 0.737658583388; 0.307299630833; 0.200564483202; -0.566745656641
```

- **Method:** Makes one axis rotation for each angle and multiplies them in order. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `TO_EULER`

**In plain words:** Gives three Euler angles for a rotation quaternion and a gimbal-lock flag.

- **Call:** `=ALGEBRAS.TO_EULER(q, order)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | range of numbers | see the limits | input | Four finite coefficients [w,x,y,z], not all zero; dimensionless. |
| `order` | number | see the limits | input | Whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz. |

- **Result:** A column of 4 cells (it spills down). The three angles in radians, then 1 at gimbal lock or else 0.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.TO_EULER({0.5,0.5,0.5,0.5},3) | 1.57079632679; 0.00000000000; 1.57079632679; 0.00000000000
```

- **Method:** Makes the rotation matrix and reads the angles from its cells with atan2. At lock the third angle is 0 and the fourth cell is 1. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `MEAN_ROTATION`

**In plain words:** Finds the weighted mean of some rotations. The sign of a quaternion has no effect.

- **Call:** `=ALGEBRAS.MEAN_ROTATION(quaternions, weights)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `quaternions` | range of numbers | see the limits | input | Finite quaternions [w,x,y,z], one per row, not all zero; dimensionless. |
| `weights` | range of numbers | see the limits | input | Finite non-negative weights, one per quaternion, with a positive sum. |

- **Result:** A column of 4 cells (it spills down). The unit quaternion [w,x,y,z] of the mean.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result. Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.MEAN_ROTATION({1,0,0,0},{1}) | 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** Adds the weighted matrices w q q^T and takes the eigenvector of the largest eigenvalue. The Excel layer does no arithmetic; it calls the library function through the wasm module.

### `ASSOCIATOR_EXACT`

**In plain words:** Compute (a b) c minus a (b c) exactly, for fractions.

- **Call:** `=ALGEBRAS.ASSOCIATOR_EXACT(sig, a_num, a_den, b_num, b_den, c_num, c_den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a_num` | range of numbers | see the limits | input | Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row. |
| `a_den` | range of numbers | see the limits | input | Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row. |
| `b_num` | range of numbers | see the limits | input | Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row. |
| `b_den` | range of numbers | see the limits | input | Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row. |
| `c_num` | range of numbers | see the limits | input | Numerators of the c fractions. Whole numbers, exactly dimension entries, read row by row. |
| `c_den` | range of numbers | see the limits | input | Denominators (not zero) of the c fractions. Whole numbers, exactly dimension entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of 2 times dimension whole numbers: the numerators, then the denominators. Product of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ASSOCIATOR_EXACT({-1},{1,2},{1,1},{3,4},{1,1},{5,6},{1,1}) | 0.00000000000; 0.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `associator_exact` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `INVERSE_EXACT`

**In plain words:** Compute the exact inverse of a fraction element.

- **Call:** `=ALGEBRAS.INVERSE_EXACT(sig, a_num, a_den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a_num` | range of numbers | see the limits | input | Numerators of the fractions. Whole numbers, exactly dimension entries, read row by row. |
| `a_den` | range of numbers | see the limits | input | Denominators (not zero) of the fractions. Whole numbers, exactly dimension entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of 2 times dimension whole numbers: the numerators, then the denominators. Reciprocal of the input units.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.INVERSE_EXACT({-1},{1,2},{2,3}) | 18.0000000000; -24.0000000000; 25.0000000000; 25.0000000000
```

- **Method:** Calls the library function `inverse_exact` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `DIV_RIGHT_EXACT`

**In plain words:** Compute the exact right quotient a times the inverse of b.

- **Call:** `=ALGEBRAS.DIV_RIGHT_EXACT(sig, a_num, a_den, b_num, b_den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a_num` | range of numbers | see the limits | input | Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row. |
| `a_den` | range of numbers | see the limits | input | Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row. |
| `b_num` | range of numbers | see the limits | input | Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row. |
| `b_den` | range of numbers | see the limits | input | Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of 2 times dimension whole numbers: the numerators, then the denominators. Unit of a over the unit of b.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DIV_RIGHT_EXACT({-1,-1},{1,2,3,4},{1,1,1,1},{1,0,0,0},{2,1,1,1}) | 2.00000000000; 4.00000000000; 6.00000000000; 8.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `div_right_exact` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `DIV_LEFT_EXACT`

**In plain words:** Compute the exact left quotient of the inverse of b times a.

- **Call:** `=ALGEBRAS.DIV_LEFT_EXACT(sig, a_num, a_den, b_num, b_den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a_num` | range of numbers | see the limits | input | Numerators of the a fractions. Whole numbers, exactly dimension entries, read row by row. |
| `a_den` | range of numbers | see the limits | input | Denominators (not zero) of the a fractions. Whole numbers, exactly dimension entries, read row by row. |
| `b_num` | range of numbers | see the limits | input | Numerators of the b fractions. Whole numbers, exactly dimension entries, read row by row. |
| `b_den` | range of numbers | see the limits | input | Denominators (not zero) of the b fractions. Whole numbers, exactly dimension entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of 2 times dimension whole numbers: the numerators, then the denominators. Unit of a over the unit of b.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DIV_LEFT_EXACT({-1,-1},{1,2,3,4},{1,1,1,1},{1,0,0,0},{2,1,1,1}) | 2.00000000000; 4.00000000000; 6.00000000000; 8.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000
```

- **Method:** Calls the library function `div_left_exact` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `ZERO_DIVISOR_QUARTIC`

**In plain words:** Compute the quartic of a sedenion with whole coordinates.

- **Call:** `=ALGEBRAS.ZERO_DIVISOR_QUARTIC(v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | range of numbers | see the limits | input | Sixteen whole numbers, read row by row. |

- **Result:** One cell with a number. Scalar whole number, at most 2^53 in size.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.ZERO_DIVISOR_QUARTIC({0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}) | 0.00000000000
```

- **Method:** Calls the library function `zero_divisor_quartic` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `LEFT_DETERMINANT`

**In plain words:** Compute the determinant of the left multiplication matrix of a sedenion with whole coordinates.

- **Call:** `=ALGEBRAS.LEFT_DETERMINANT(v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | range of numbers | see the limits | input | Sixteen whole numbers, read row by row. |

- **Result:** One cell with a number. Scalar whole number, at most 2^53 in size.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.LEFT_DETERMINANT({0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}) | 0.00000000000
```

- **Method:** Calls the library function `left_determinant` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `DIV_RIGHT_U`

**In plain words:** Compute the right quotient with its covariance.

- **Call:** `=ALGEBRAS.DIV_RIGHT_U(sig, a, b, cov_a, cov_b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | see the limits | input | Finite coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | see the limits | input | Finite coordinates, exactly dimension entries, read row by row. |
| `cov_a` | range of numbers | see the limits | input | Finite covariance of a, dimension squared entries, read row by row. |
| `cov_b` | range of numbers | see the limits | input | Finite covariance of b, dimension squared entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of dimension coefficients, then dimension squared covariance entries.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DIV_RIGHT_U({-1},{1,2},{2,1},{0.01,0,0,0.01},{0.01,0,0,0.01}) | 0.800000000000; 0.600000000000; 0.00400000000000; 0.00000000000; 0.00000000000; 0.00400000000000
```

- **Method:** Calls the library function `div_right_u` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `DIV_LEFT_U`

**In plain words:** Compute the left quotient with its covariance.

- **Call:** `=ALGEBRAS.DIV_LEFT_U(sig, a, b, cov_a, cov_b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `a` | range of numbers | see the limits | input | Finite coordinates, exactly dimension entries, read row by row. |
| `b` | range of numbers | see the limits | input | Finite coordinates, exactly dimension entries, read row by row. |
| `cov_a` | range of numbers | see the limits | input | Finite covariance of a, dimension squared entries, read row by row. |
| `cov_b` | range of numbers | see the limits | input | Finite covariance of b, dimension squared entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of dimension coefficients, then dimension squared covariance entries.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.DIV_LEFT_U({-1},{1,2},{2,1},{0.01,0,0,0.01},{0.01,0,0,0.01}) | 0.800000000000; 0.600000000000; 0.00400000000000; 0.00000000000; 0.00000000000; 0.00400000000000
```

- **Method:** Calls the library function `div_left_u` through the wasm module (`division` call group); the Excel layer does no arithmetic.

### `EVALUATE_U`

**In plain words:** Evaluate an expression with the covariance of its inputs.

- **Call:** `=ALGEBRAS.EVALUATE_U(sig, steps, count, inputs, covs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | range of numbers | see the limits | input | Dimensionless gammas in {-1,0,1}, at most six, read row by row. |
| `steps` | range of numbers | see the limits | input | Step codes, read row by row: an input number from 0, then -1 multiply, -2 add, -3 subtract, -4 negate, -5 conjugate, -6 invert. |
| `count` | number | see the limits | input | Dimensionless whole number of inputs. |
| `inputs` | range of numbers | see the limits | input | Finite coordinates, count times dimension entries, read row by row. |
| `covs` | range of numbers | see the limits | input | Finite covariances, count times dimension squared entries, read row by row. |

- **Result:** A column of cells (it spills down). Column of dimension coefficients, then dimension squared covariance entries.
- **Errors:**
  - `#NUM!`: an input is invalid, not a whole number where one is needed, out of its range, or a step has no finite result (a zero norm or a zero denominator gives this error). Correct the value in the cell, then enter the formula again.
  - `#VALUE!`: a range has the wrong number of cells. Give each range exactly as many cells as the limits above say.
- **Example:**

```text
=ALGEBRAS.EVALUATE_U({},{0,0,-1},1,{2},{0.25}) | 4.00000000000; 4.00000000000
```

- **Method:** Calls the library function `evaluate_u` through the wasm module (`division` call group); the Excel layer does no arithmetic.

## Worked examples

<!-- worked examples of excel/examples/new_functions.ts -->

Two examples use the functions for integral octonions and zero divisors. Integral octonions are written in doubled coordinates: the pair `[4 2 0 0 0 0 0 0]` is the octonion 2 + e1.

**Division with remainder of integral octonions.** `OCTONION_DIV_REM_RIGHT` divides `a` by `b` in order 1 and returns the quotient `q` and the remainder `r` with `a = q b + r`. The norm of `r` is at most half the norm of `b`.

**The zero divisors of dimension 32.** The element `e1 + e10` of the algebra of five doublings is a zero divisor. `IS_ZERO_DIVISOR_IN` tests it, `ANNIHILATOR_IN` gives the vectors that it kills (the first cell is their count), and `TWO_TERM_ZERO_DIVISOR_COUNT` counts the two-term zero divisors of the algebra.

```typescript
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import {
  annihilator_in,
  is_zero_divisor_in,
  octonion_div_rem_right,
  octonion_norm,
  two_term_zero_divisor_count,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath)
  throw new Error("Usage: node --experimental-strip-types new_functions.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

// Division with remainder of integral octonions of order 1, in doubled coordinates: a = q b + r.
const a = [[9, 5, 3, 7, 1, 1, 1, 1]];
const b = [[4, 2, 0, 0, 0, 0, 0, 0]];
const result = octonion_div_rem_right(1, a, b).map((row): number => row[0] ?? NaN);
const q = result.slice(0, 8);
const r = result.slice(8);
console.log("q = [" + q.join(" ") + "]");
console.log("r = [" + r.join(" ") + "]");
console.log(
  "norm b = " + String(octonion_norm(1, b)) + ", norm r = " + String(octonion_norm(1, [r])),
);

// The zero divisors of dimension 32: e1 + e10 in the algebra of five doublings.
const sig = [[-1, -1, -1, -1, -1]];
const v = [Array.from({ length: 32 }, (_, i): number => (i === 1 || i === 10 ? 1 : 0))];
console.log("zero divisor: " + (is_zero_divisor_in(sig, 0, v) ? "TRUE" : "FALSE"));
console.log("annihilator: " + String(annihilator_in(sig, 0, v)[0]?.[0]) + " vectors of 32 cells");
const count = two_term_zero_divisor_count(5);
console.log(
  "two-term: " + String(count[0]?.[0]) + " elements in " + String(count[1]?.[0]) + " planes",
);
```

```text
q = [4 0 0 4 0 0 0 0]
r = [1 1 -1 -1 1 1 1 1]
norm b = 5, norm r = 2
zero divisor: TRUE
annihilator: 8 vectors of 32 cells
two-term: 588 elements in 294 planes
```

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| A bad input: a bad gamma, an input that is not finite, an index out of range (`InvalidInput`) | `#NUM!` | The argument name, then the reason, when the reason names an argument |
| No value exists: a zero-norm inverse, a point outside the domain, an overflow (`NoValue`) | `#NUM!` | The reason, with the argument name if there is one |
| Any other failure, for example a range of the wrong length (`bad_call`) | `#VALUE!` | The reason, with the argument name if there is one |

Hover over an error cell to read the message. For example, the zero inverse gives `#NUM!` with `the element is 0`. A complex range of the wrong length gives `#VALUE!` with `wrong argument count`. No numerical failure gives `#N/A` today. An intermediate result can overflow even when a rearranged formula would fit. A norm can be negative or zero in some algebras.

## Number types

The add-in uses double precision (`f64`) only. It has no integer mode and no single-precision (`f32`) mode. Every cell value is read as a finite `f64`. `TRUE` and `FALSE` are the results of the property tests.

## Accuracy

The tests call every function of the add-in and compare the answer with the Rust library bit by bit in double precision. They also compare the kind of every error. The largest difference is zero bits: the add-in gives the same bits as the library. The tests run in Node over the WebAssembly module, not inside Excel.

## Release notes

The Excel add-in has no release number. It is in this repository and in no package registry. The library under it has these releases, newest first:

- Unreleased: the Excel add-in has a page for each function, with an example whose output a test checks.
- Rust 0.1.1 (2026-12-08): the README of the crate is written for users.
- Rust 0.1.0 (2026-12-07): the first release of the crate `ricemath-algebras` with products, norms, algebra tests, division, exponentials, split-complex numbers, split quaternions, dual numbers and matrices.

See the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

## Help

If something does not work, or a page is unclear, open an issue: [github.com/ricemath/ricemath-algebras/issues](https://github.com/ricemath/ricemath-algebras/issues). For the XLL add-in see [the XLL page](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel-xll.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

## Technical notes

These notes are for people who work on the add-in.

### Status

The Office.js add-in is implemented locally. Nothing is published to AppSource or npm. The XLL chain follows. The owner must check this add-in in Excel.

### How it works
`excel/src/functions.html` loads Office.js and the shared runtime entry `register.js`.
On `Office.onReady`, registration loads the adjacent `ricemath_algebras_wasm.wasm` through `wasm/js/algebras.js`, calls `setEngine`, installs the Excel error factory and associates all 55 IDs with `excel/src/functions.ts` exports.
The manifest selects a long-lived shared runtime and namespace `ALGEBRAS`.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the functions' JSDoc. Its `--check` mode rejects stale metadata; do not edit the JSON by hand.
The build emits JavaScript from erasable TypeScript and copies the page, metadata, manifest, wasm wrapper and module into the output tree.
Calculations call Rust through the wasm numeric ABI; there is no runtime npm dependency.
The gate compares every exported function with native fixture results by double-precision bits and error kinds.
See [the wasm guide](wasm.md) for the ABI, result lifetime and native bit comparison.

### Lint and tests
Install tools once on the host, outside the repository (an owner setup step, never run by the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host prefix. The gate prepends its `node_modules/.bin`
and the ESLint configuration resolves its TypeScript tools there.
Run `nice -n 10 tools/gate.sh` from the checkout; a successful run ends with `GATE GREEN`.
Its Excel steps are:

| Step | Checks |
|---|---|
| Excel: functions.json matches the JSDoc | `node excel/tools/addin.mjs functions-json --check` |
| Excel: tsc --strict --noEmit | Strict erasable TypeScript for the source and every `excel/tests/*.test.ts` |
| Excel: eslint (typescript-eslint strict) and prettier --check | Typed ESLint for source and tests, reasoned lint exceptions, Prettier for all of `excel/` |
| Excel: manifest check | `node excel/tools/addin.mjs check-manifest` checks local XML, GUID, version, namespace and resources |
| Excel: custom functions under Node over the wasm module | Every `excel/tests/*.test.ts` with `node:test`, no Excel host |
| Excel: add-in build | `node excel/tools/addin.mjs build target/excel/dist` |

Prerequisite checks require the declared host tools and Rust targets; unavailable optional ESLint or Prettier checks print `SKIPPED:`.
Lint exceptions use `// eslint-disable-next-line <rule> -- <reason>` on the preceding line.

For focused documentation checks after building the wasm module:

```sh
RICEMATH_ALGEBRAS_WASM="$PWD/target/wasm/ricemath_algebras_wasm.wasm" \
  node --experimental-strip-types --test excel/tests/docs.test.ts
```

The full Excel suite also needs `RICEMATH_ALGEBRAS_RESULTS`, the native fixture-result file prepared by the gate's WebAssembly step.
Documentation tests compare example output and embedded source, check every metadata ID and required section, and reject changed, missing or extra output lines with the document line number.

### Example program

Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_algebras_wasm.wasm
```

The output is captured from the module, and the test keeps it equal to the Quick start block.

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import { dual_sin, exp, inverse, norm, split_polar } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function format(value: number | number[][]): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value
    .map((row): string => row.map((cell): string => cell.toPrecision(12)).join(", "))
    .join("; ");
}

const examples: readonly [string, () => number | number[][]][] = [
  ["=ALGEBRAS.NORM({-1},{3,4})", (): number => norm([[-1]], [[3, 4]])],
  ["=ALGEBRAS.INVERSE({-1},{1,2})", (): number[][] => inverse([[-1]], [[1, 2]])],
  ["=ALGEBRAS.EXP({-1},{0,1})", (): number[][] => exp([[-1]], [[0, 1]])],
  ["=ALGEBRAS.DUAL_SIN({0.5,1})", (): number[][] => dual_sin([[0.5, 1]])],
  ["=ALGEBRAS.SPLIT_POLAR({2,1})", (): number[][] => split_polar([[2, 1]])],
  ["=ALGEBRAS.INVERSE({-1},{0,0})", (): number[][] => inverse([[-1]], [[0, 0]])],
  ["=ALGEBRAS.NORM({-1},{3})", (): number => norm([[-1]], [[3]])],
];

console.log("Formula | Result (columns separated by commas; rows by semicolons)");
for (const [formula, calculate] of examples) {
  let result: string;
  try {
    result = format(calculate());
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    result = error.message;
  }
  console.log(`${formula} | ${result}`);
}
```

The example of each function section comes from `excel/examples/functions.ts`. Run it the same way. The test `excel/tests/docs.test.ts` runs it and checks that every line is in the page.

Owner steps for Excel itself are not run by the gate. The gate runs the local build.

<!-- user-page -->
