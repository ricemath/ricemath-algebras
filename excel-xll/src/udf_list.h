#ifndef TYPE_dualpow
#define TYPE_dualpow "QQB$"
#define TYPE_element "QQQ$"
#define TYPE_power "QQQB$"
#define TYPE_matrix "QQQ$"
#define TYPE_cross "QQQ$"
#define TYPE_pairs "QQB$"
#define TYPE_predicate "QQQQ$"
#define TYPE_property "QQ$"
#define TYPE_fixed2 "QQ$"
#define TYPE_fixed4 "QQ$"
#define TYPE_kind "QQ$"
#define TYPE_polar "QBB$"
#endif
/* C export suffix, Excel id, call shape, function help (including units). */
UDF(basis_product, BASIS_PRODUCT, basis, "Multiply two basis elements. Dimensionless row: sign (-1, 0 or 1), index.")
UDF(dual_sin, DUAL_SIN, dual, "Sine with a forward derivative. Input [a,b]: radians, tangent seed; row [value, derivative], dimensionless.")
UDF(dual_cos, DUAL_COS, dual, "Cosine with a forward derivative. Input [a,b]: radians, tangent seed; row [value, derivative], dimensionless.")
UDF(dual_tan, DUAL_TAN, dual, "Tangent with a forward derivative. Input [a,b]: radians away from poles, tangent seed; dimensionless result row.")
UDF(dual_sinh, DUAL_SINH, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_cosh, DUAL_COSH, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_tanh, DUAL_TANH, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_atan, DUAL_ATAN, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(dual_sqrt, DUAL_SQRT, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_asin, DUAL_ASIN, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(dual_acos, DUAL_ACOS, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(dual_asinh, DUAL_ASINH, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_acosh, DUAL_ACOSH, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_atanh, DUAL_ATANH, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_exp_m1, DUAL_EXP_M1, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_ln_1p, DUAL_LN_1P, dual, "Input [value, tangent seed]; row [value, seeded derivative]. Dimensionless.")
UDF(dual_powf, DUAL_POWF, dualpow, "Input dual row and real exponent; row [value, seeded derivative]. Dimensionless.")
UDF(exp, EXP, element, "Signature gammas and element coefficients; result coefficient row. Dimensionless.")
UDF(ln, LN, element, "Signature gammas and element coefficients; result coefficient row. Dimensionless.")
UDF(sin, SIN, element, "Signature gammas and element coefficients; result coefficient row. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(cos, COS, element, "Signature gammas and element coefficients; result coefficient row. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(sinh, SINH, element, "Signature gammas and element coefficients; result coefficient row. Dimensionless.")
UDF(cosh, COSH, element, "Signature gammas and element coefficients; result coefficient row. Dimensionless.")
UDF(powf, POWF, power, "Signature, coefficient row and real exponent; result coefficient row. Dimensionless.")
UDF(left_mul_matrix, LEFT_MUL_MATRIX, matrix, "Signature and coefficient row; flattened row-major multiplication matrix. Dimensionless.")
UDF(right_mul_matrix, RIGHT_MUL_MATRIX, matrix, "Signature and coefficient row; flattened row-major multiplication matrix. Dimensionless.")
UDF(cross7, CROSS7, cross, "Two seven-coefficient rows; cross product row, input-product units. Dimensionless.")
UDF(two_term_zero_divisors, TWO_TERM_ZERO_DIVISORS, pairs, "Signature and integer capacity 0..682; row [total, i,j,s,k,l,t,...] in basis order. Dimensionless.")
UDF(is_zero_divisor_pair, IS_ZERO_DIVISOR_PAIR, predicate, "Signature and two element rows; numeric 0 or 1. Dimensionless.")
UDF(is_commutative, IS_COMMUTATIVE, property, "Signature gammas; numeric 0 or 1. Dimensionless.")
UDF(is_associative, IS_ASSOCIATIVE, property, "Signature gammas; numeric 0 or 1. Dimensionless.")
UDF(is_alternative, IS_ALTERNATIVE, property, "Signature gammas; numeric 0 or 1. Dimensionless.")
UDF(is_flexible, IS_FLEXIBLE, property, "Signature gammas; numeric 0 or 1. Dimensionless.")
UDF(is_composition, IS_COMPOSITION, property, "Signature gammas; numeric 0 or 1. Dimensionless.")
UDF(split_polar, SPLIT_POLAR, fixed2, "Two-coefficient input; two-coefficient result row. Dimensionless.")
UDF(to_null_basis, TO_NULL_BASIS, fixed2, "Two-coefficient input; two-coefficient result row. Dimensionless.")
UDF(from_null_basis, FROM_NULL_BASIS, fixed2, "Two-coefficient input; two-coefficient result row. Dimensionless.")
UDF(split_sqrt, SPLIT_SQRT, fixed2, "Two-coefficient input; two-coefficient result row. Dimensionless.")
UDF(split_sin, SPLIT_SIN, fixed2, "Two-coefficient input; two-coefficient result row. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(split_cos, SPLIT_COS, fixed2, "Two-coefficient input; two-coefficient result row. Radians for trigonometric input or inverse-trigonometric output; otherwise dimensionless.")
UDF(split_quaternion_to_matrix, SPLIT_QUATERNION_TO_MATRIX, fixed4, "Four coefficients, matrices in row-major order; four-coefficient result row. Dimensionless.")
UDF(split_quaternion_from_matrix, SPLIT_QUATERNION_FROM_MATRIX, fixed4, "Four coefficients, matrices in row-major order; four-coefficient result row. Dimensionless.")
UDF(split_quaternion_kind, SPLIT_QUATERNION_KIND, kind, "Four split-quaternion coefficients; numeric kind -1, 0 or 1. Dimensionless.")
UDF(split_from_polar, SPLIT_FROM_POLAR, polar, "Polar radius rho and hyperbolic angle phi; split-complex coefficient row. Dimensionless.")
