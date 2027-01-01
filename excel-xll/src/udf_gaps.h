/* Additional worksheet bindings. Values are dimensionless unless the input supplies units. */
#ifndef TYPE_gnorm
#define TYPE_gnorm "QQQ$"
#endif
#ifndef TYPE_gversion
#define TYPE_gversion "Q$"
#endif
#ifndef TYPE_grot
#define TYPE_grot "QQ$"
#endif
#ifndef TYPE_geuler
#define TYPE_geuler "QQB$"
#endif
#ifndef TYPE_gmean
#define TYPE_gmean "QQQ$"
#endif
#ifndef TYPE_gbracket
#define TYPE_gbracket "QB$"
#endif
#ifndef TYPE_gcheck
#define TYPE_gcheck "QQB$"
#endif
#ifndef TYPE_gnext
#define TYPE_gnext "QQ$"
#endif
#ifndef TYPE_gconj
#define TYPE_gconj "QQQ$"
#endif
#ifndef TYPE_gassoc
#define TYPE_gassoc "QQQQQ$"
#endif
#ifndef TYPE_geval
#define TYPE_geval "QQQQ$"
#endif
#ifndef TYPE_gorders
#define TYPE_gorders "QQQ$"
#endif
#ifndef TYPE_gratio
#define TYPE_gratio "QQ$"
#endif
#ifndef TYPE_gexact1
#define TYPE_gexact1 "QQQ$"
#endif
#ifndef TYPE_gexact2
#define TYPE_gexact2 "QQQQ$"
#endif
#ifndef TYPE_gexact3
#define TYPE_gexact3 "QQQQQ$"
#endif
UDF(cd_mul, CD_MUL, div2, "Signature and two coefficient rows; product row.")
UDF(cd_norm, CD_NORM, gnorm, "Signature and coefficient row; squared norm.")
UDF(division_inverse, DIVISION_INVERSE, element, "Signature and coefficient row; inverse row.")
UDF(division_div_left, DIVISION_DIV_LEFT, div2, "Signature and two coefficient rows; left quotient.")
UDF(division_div_right, DIVISION_DIV_RIGHT, div2, "Signature and two coefficient rows; right quotient.")
UDF(version, VERSION, gversion, "Library version as text. No arguments.")
UDF(rotation_from_matrix, ROTATION_FROM_MATRIX, grot, "Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians.")
UDF(from_rotation_vector, FROM_ROTATION_VECTOR, grot, "Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians.")
UDF(to_rotation_vector, TO_ROTATION_VECTOR, grot, "Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians.")
UDF(to_axis_angle, TO_AXIS_ANGLE, grot, "Matrix (9 values), rotation vector (3 radians), or quaternion (4 values), as appropriate; conversion row. Axis-angle returns axis then angle in radians.")
UDF(from_euler, FROM_EULER, geuler, "Angles in radians or quaternion, and Euler order 0..11; quaternion or [angles, gimbal flag].")
UDF(to_euler, TO_EULER, geuler, "Angles in radians or quaternion, and Euler order 0..11; quaternion or [angles, gimbal flag].")
UDF(mean_rotation, MEAN_ROTATION, gmean, "Quaternion rows flattened (4 per quaternion) and weight row; mean quaternion. At most 64 quaternions.")
UDF(bracketing_length, BRACKETING_LENGTH, gbracket, "Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors.")
UDF(bracketing_count, BRACKETING_COUNT, gbracket, "Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors.")
UDF(left_bracketing, LEFT_BRACKETING, gbracket, "Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors.")
UDF(right_bracketing, RIGHT_BRACKETING, gbracket, "Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors.")
UDF(balanced_bracketing, BALANCED_BRACKETING, gbracket, "Positive factor count; length, exact count as text, or postfix step row. Step rows support at most 2048 factors.")
UDF(check_expression, CHECK_EXPRESSION, gcheck, "Postfix step row and input count; required stack size. Codes: input >=0; mul -1, add -2, sub -3, neg -4, conj -5, inverse -6.")
UDF(next_bracketing, NEXT_BRACKETING, gnext, "Postfix step row; row [more flag, next steps]. Last bracketing returns flag 0 and unchanged steps.")
UDF(conj_interval, CONJ_INTERVAL, gconj, "Signature and interval row [lo,hi,...]; conjugate interval row.")
UDF(associator_interval, ASSOCIATOR_INTERVAL, gassoc, "Signature and three interval rows [lo,hi,...]; associator interval row.")
UDF(evaluate_interval, EVALUATE_INTERVAL, geval, "Signature, postfix steps and flattened input intervals [lo,hi,...]; result interval row.")
UDF(product_all_orders_interval, PRODUCT_ALL_ORDERS_INTERVAL, gorders, "Signature and flattened factor intervals [lo,hi,...]; interval bound over every bracketing.")
UDF(ratio_new, RATIO_NEW, gratio, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(ratio_inverse, RATIO_INVERSE, gratio, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(inverse_exact, INVERSE_EXACT, gexact1, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(div_left_exact, DIV_LEFT_EXACT, gexact2, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(div_right_exact, DIV_RIGHT_EXACT, gexact2, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(associator_exact, ASSOCIATOR_EXACT, gexact3, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(zero_divisor_quartic, ZERO_DIVISOR_QUARTIC, gratio, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
UDF(left_determinant, LEFT_DETERMINANT, gratio, "Exact fraction text p/q (signed 128-bit integers); elements use semicolon-separated fractions. Result is exact text. Algebra operations take signature first; quartic and determinant take 16 fractions.")
