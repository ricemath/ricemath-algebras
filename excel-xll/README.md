# Excel XLL worksheet functions

The 64-bit Windows XLL binds the C library directly. Worksheet names use the
`ALGEBRAS.` prefix. Load the add-in as described in [the XLL guide](../docs/excel-xll.md).
The existing functions and examples are listed in that guide. The additional
functions below complete the 32-function language coverage task.

Numeric inputs must be finite. Invalid shapes, invalid arguments and unavailable
results return `#NUM!`. Signature rows contain gammas -1, 0 or 1 (at most six).
Coefficient rows contain exactly 2^levels values. Matrices are row-major.

Exact inputs are ASCII text: a fraction is `p/q` or `p`, and an algebra element is
one text cell with semicolon-separated fractions. Signed 128-bit numerators and
denominators retain every digit; input text is limited to 2000 characters.
Exact outputs spill as a row of text fractions, with positive denominators.
`BRACKETING_COUNT` also returns text so counts above 2^53 remain exact.
`BRACKETING_LENGTH` accepts factor counts up to 2^52 so its numeric output is exact.

Euler orders are 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx,
8 yxy, 9 yzy, 10 zxz and 11 zyz. `TO_EULER` returns three angles in radians,
then a 0/1 gimbal-lock flag. `TO_AXIS_ANGLE` returns three axis components,
then the angle in radians. `NEXT_BRACKETING` returns the 0/1 continuation flag,
then the step codes; it does not mutate worksheet inputs.

Expression rows hold at most 4096 steps. Flattened interval inputs hold at most
2048 intervals. Each element has 2^levels intervals. Evaluation derives the
input count from this shape, and product bounds derive the factor count.
`CHECK_EXPRESSION` takes steps and input count. `EVALUATE_INTERVAL` takes
signature, steps and intervals. Other interval functions take signature first.

`RATIO_NEW` and `RATIO_INVERSE` take one fraction text. `INVERSE_EXACT` takes
signature and element text; exact quotients take signature, dividend and divisor;
`ASSOCIATOR_EXACT` takes signature and three element texts. `LEFT_DETERMINANT`
and `ZERO_DIVISOR_QUARTIC` take one text cell of 16 fractions.
`VERSION` takes no arguments. All other argument order follows the table.

| Worksheet function | Arguments and result |
| --- | --- |
| `ALGEBRAS.CD_MUL` | Signature and two coefficient rows; product row. |
| `ALGEBRAS.CD_NORM` | Signature and coefficient row; squared norm. |
| `ALGEBRAS.DIVISION_INVERSE` | Signature and coefficient row; inverse row. |
| `ALGEBRAS.DIVISION_DIV_LEFT` | Signature and two coefficient rows; left quotient. |
| `ALGEBRAS.DIVISION_DIV_RIGHT` | Signature and two coefficient rows; right quotient. |
| `ALGEBRAS.VERSION` | Library version as text. No arguments. |
| `ALGEBRAS.ROTATION_FROM_MATRIX` | Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians. |
| `ALGEBRAS.FROM_ROTATION_VECTOR` | Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians. |
| `ALGEBRAS.TO_ROTATION_VECTOR` | Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians. |
| `ALGEBRAS.TO_AXIS_ANGLE` | Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians. |
| `ALGEBRAS.FROM_EULER` | Angles in radians or quaternion, and Euler order 0..11; quaternion or [angles, gimbal flag]. |
| `ALGEBRAS.TO_EULER` | Angles in radians or quaternion, and Euler order 0..11; quaternion or [angles, gimbal flag]. |
| `ALGEBRAS.MEAN_ROTATION` | Quaternion rows flattened (4 per quaternion) and weight row; mean quaternion. At most 64 quaternions. |
| `ALGEBRAS.BRACKETING_LENGTH` | Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors. |
| `ALGEBRAS.BRACKETING_COUNT` | Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors. |
| `ALGEBRAS.LEFT_BRACKETING` | Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors. |
| `ALGEBRAS.RIGHT_BRACKETING` | Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors. |
| `ALGEBRAS.BALANCED_BRACKETING` | Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors. |
| `ALGEBRAS.CHECK_EXPRESSION` | Postfix step row and input count; required stack size. Codes: input >=0; mul -1, add -2, sub -3, neg -4, conj -5, inverse -6. |
| `ALGEBRAS.NEXT_BRACKETING` | Postfix step row; row [more flag, next steps]. Last bracketing returns flag 0 and unchanged steps. |
| `ALGEBRAS.CONJ_INTERVAL` | Signature and interval row [lo,hi,...]; conjugate interval row. |
| `ALGEBRAS.ASSOCIATOR_INTERVAL` | Signature and three interval rows [lo,hi,...]; associator interval row. |
| `ALGEBRAS.EVALUATE_INTERVAL` | Signature, postfix steps and flattened input intervals [lo,hi,...]; result interval row. |
| `ALGEBRAS.PRODUCT_ALL_ORDERS_INTERVAL` | Signature and flattened factor intervals [lo,hi,...]; interval bound over every bracketing. |
| `ALGEBRAS.RATIO_NEW` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.RATIO_INVERSE` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.INVERSE_EXACT` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.DIV_LEFT_EXACT` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.DIV_RIGHT_EXACT` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.ASSOCIATOR_EXACT` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.ZERO_DIVISOR_QUARTIC` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |
| `ALGEBRAS.LEFT_DETERMINANT` | Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions. |

All arithmetic is performed by the C library. Norms have squared input units;
products multiply units; quotients divide units; conjugation preserves units.
The quartic and determinant have input units raised to powers four and sixteen.
Quaternion rotations are dimensionless and angles use radians.

The existing harness runs registration checks, bit comparisons against
`tests/data/plain_api.tsv`, C comparisons for expression/interval/exact operations,
and invalid-input cases. `tests/gap_checks.h` adds these checks to `xll_exact`.
