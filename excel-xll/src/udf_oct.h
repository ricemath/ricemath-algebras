/* Third UDF list: integral octonions, zero divisors and octonion symmetries (function numbers 55 to 101).
 * The order of the rows is the order of the function numbers. C export suffix, Excel id, call shape, help. */
#ifndef TYPE_o_b
#define TYPE_o_b "QB$"
#define TYPE_o_bb "QBB$"
#define TYPE_o_q "QQ$"
#define TYPE_o_bq "QBQ$"
#define TYPE_o_qq "QQQ$"
#define TYPE_o_bqq "QBQQ$"
#define TYPE_o_qqq "QQQQ$"
#define TYPE_o_qbq "QQBQ$"
#define TYPE_o_qb "QQB$"
#define TYPE_o_none "Q$"
#endif
UDF(is_hurwitz, IS_HURWITZ, o_q, "Four whole numbers, the doubled coordinates; numeric 0 or 1. Dimensionless.")
UDF(is_integral_octonion, IS_INTEGRAL_OCTONION, o_bq, "Order 1 through 7 and eight doubled coordinates; numeric 0 or 1. Dimensionless.")
UDF(hurwitz_mul, HURWITZ_MUL, o_qq, "Two rows of four doubled coordinates; row of four, in the product of the input units.")
UDF(hurwitz_norm, HURWITZ_NORM, o_q, "Row of four doubled coordinates; whole number norm, in squared input units.")
UDF(integral_octonion_mul, INTEGRAL_OCTONION_MUL, o_bqq, "Order 1 through 7 and two rows of eight doubled coordinates; row of eight, in the product of the input units.")
UDF(octonion_norm, OCTONION_NORM, o_bq, "Order 1 through 7 and a row of eight doubled coordinates; whole number norm, in squared input units.")
UDF(hurwitz_count, HURWITZ_COUNT, o_b, "Whole number norm n 0 or more; count of Hurwitz quaternions of that norm. Dimensionless.")
UDF(octonion_count, OCTONION_COUNT, o_b, "Whole number norm n 0 or more; count of integral octonions of that norm. Dimensionless.")
UDF(hurwitz_for_each, HURWITZ_FOR_EACH, o_b, "Whole number norm n 0 or more; one row of all elements, four doubled coordinates each, in order. At most 4096 values.")
UDF(octonion_for_each, OCTONION_FOR_EACH, o_bb, "Order 1 through 7 and whole number norm; one row of all elements, eight doubled coordinates each. At most 4096 values.")
UDF(hurwitz_unit, HURWITZ_UNIT, o_b, "Index 0 through 23; row of four doubled coordinates. Dimensionless.")
UDF(octonion_unit, OCTONION_UNIT, o_bb, "Order 1 through 7 and index 0 through 239; row of eight doubled coordinates. Dimensionless.")
UDF(hurwitz_nearest, HURWITZ_NEAREST, o_q, "Row of four finite coordinates; the nearest Hurwitz quaternion as four doubled coordinates, in input units.")
UDF(hurwitz_nearest_exact, HURWITZ_NEAREST_EXACT, o_qq, "Four whole numerators and four positive whole denominators; four doubled coordinates, in the units of numerator over denominator.")
UDF(octonion_nearest, OCTONION_NEAREST, o_bq, "Order 1 through 7 and eight finite coordinates; eight doubled coordinates, in input units.")
UDF(octonion_nearest_exact, OCTONION_NEAREST_EXACT, o_bqq, "Order 1 through 7, eight whole numerators, eight positive whole denominators; eight doubled coordinates.")
UDF(hurwitz_div_rem_right, HURWITZ_DIV_REM_RIGHT, o_qq, "Two rows of four doubled coordinates a and b; row of quotient then remainder (8 values) with a = q b + r.")
UDF(hurwitz_div_rem_left, HURWITZ_DIV_REM_LEFT, o_qq, "Two rows of four doubled coordinates a and b; row of quotient then remainder (8 values) with a = b q + r.")
UDF(octonion_div_rem_right, OCTONION_DIV_REM_RIGHT, o_bqq, "Order 1 through 7 and two rows of eight doubled coordinates; row of quotient then remainder (16 values), right division.")
UDF(octonion_div_rem_left, OCTONION_DIV_REM_LEFT, o_bqq, "Order 1 through 7 and two rows of eight doubled coordinates; row of quotient then remainder (16 values), left division.")
UDF(zero_divisor_work_len, ZERO_DIVISOR_WORK_LEN, o_b, "Levels 0 through 8 (values above 8 count as 8); length of the work array. Dimensionless.")
UDF(is_zero_divisor_in, IS_ZERO_DIVISOR_IN, o_qbq, "Signature gammas, side 0 (left) or 1 (right) and whole number coefficients; numeric 0 or 1. Dimensionless.")
UDF(is_zero_divisor_float_in, IS_ZERO_DIVISOR_FLOAT_IN, o_qbq, "Signature gammas, side 0 or 1 and float coefficients; numeric 0 (no), 1 (yes) or 2 (unknown). Dimensionless.")
UDF(annihilator_in, ANNIHILATOR_IN, o_qbq, "Signature gammas, side 0 or 1 and whole number coefficients; row [count, basis elements row by row]. Dimensionless.")
UDF(annihilator_float_in, ANNIHILATOR_FLOAT_IN, o_qbq, "Signature gammas, side 0 or 1 and float coefficients; row [count, basis elements row by row]. Dimensionless.")
UDF(two_term_zero_divisor_count, TWO_TERM_ZERO_DIVISOR_COUNT, o_b, "Levels; row [elements, planes]. Dimensionless.")
UDF(two_term_zero_divisor_planes, TWO_TERM_ZERO_DIVISOR_PLANES, o_b, "Levels; row [count, index pairs]. Dimensionless.")
UDF(annihilator_angles, ANNIHILATOR_ANGLES, o_qq, "Two sedenion rows of 16 coefficients; row of four angles in radians.")
UDF(zero_divisor_from_octonions, ZERO_DIVISOR_FROM_OCTONIONS, o_qq, "Two rows of seven coefficients; row of 16 sedenion coefficients, in the product of the input units.")
UDF(derivation_matrix, DERIVATION_MATRIX, o_qq, "Two rows of eight coefficients; 8 by 8 matrix, row by row in one row. Dimensionless.")
UDF(is_derivation, IS_DERIVATION, o_q, "Matrix of 64 coefficients, row by row; numeric 0 or 1. Dimensionless.")
UDF(is_automorphism, IS_AUTOMORPHISM, o_q, "Matrix of 64 coefficients, row by row; numeric 0 or 1. Dimensionless.")
UDF(derivation_basis, DERIVATION_BASIS, o_none, "No input; the 14 basis derivations, 64 values each, in one row. Dimensionless.")
UDF(automorphism_from_triple, AUTOMORPHISM_FROM_TRIPLE, o_q, "Three rows of eight coefficients (24 values); 8 by 8 matrix in one row. Dimensionless.")
UDF(triality_matrices, TRIALITY_MATRICES, o_q, "Row of eight coefficients; three 8 by 8 matrices in one row (192 values). Dimensionless.")
UDF(triality_identity_holds, TRIALITY_IDENTITY_HOLDS, o_qqq, "Three rows of eight coefficients u, x, y; numeric 0 or 1. Dimensionless.")
UDF(derivation_matrix_i64, DERIVATION_MATRIX_I64, o_qq, "Two rows of eight whole numbers; 8 by 8 whole number matrix in one row. Dimensionless.")
UDF(is_derivation_i64, IS_DERIVATION_I64, o_q, "Matrix of 64 whole numbers, row by row; numeric 0 or 1. Dimensionless.")
UDF(is_automorphism_i64, IS_AUTOMORPHISM_I64, o_q, "Matrix of 64 whole numbers, row by row; numeric 0 or 1. Dimensionless.")
UDF(derivation_basis_i64, DERIVATION_BASIS_I64, o_none, "No input; the 14 whole number basis derivations, 64 values each, in one row. Dimensionless.")
UDF(automorphism_from_triple_i64, AUTOMORPHISM_FROM_TRIPLE_I64, o_q, "Three rows of eight whole numbers (24 values); 8 by 8 whole number matrix in one row. Dimensionless.")
UDF(triality_matrices_i64, TRIALITY_MATRICES_I64, o_q, "Row of eight whole numbers; three 8 by 8 whole number matrices in one row. Dimensionless.")
UDF(triality_identity_holds_i64, TRIALITY_IDENTITY_HOLDS_I64, o_qqq, "Three rows of eight whole numbers u, x, y; numeric 0 or 1. Dimensionless.")
UDF(derivation_defect, DERIVATION_DEFECT, o_q, "Matrix of 64 coefficients, row by row; defect as a number, in matrix units.")
UDF(automorphism_defect, AUTOMORPHISM_DEFECT, o_q, "Matrix of 64 coefficients, row by row; defect as a number, in matrix units.")
UDF(automorphism_from_triple_float, AUTOMORPHISM_FROM_TRIPLE_FLOAT, o_qb, "Three rows of eight coefficients (24 values) and a tolerance; 8 by 8 matrix in one row. Dimensionless.")
UDF(exp_derivation, EXP_DERIVATION, o_q, "Derivation matrix of 64 coefficients, row by row; row of the 64 matrix values then the defect. Dimensionless.")
