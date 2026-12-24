/* Second UDF list: rotations, interval bounds and exact fractions as text.
 * C export suffix, Excel id, call shape, function help (including units). */
UDF(rotate, ROTATE, rot, "Rotate a vector. Quaternion row (w,x,y,z) and vector row (x,y,z) in any one unit; result row in that unit.")
UDF(rotation_to_matrix, ROTATION_TO_MATRIX, qmat, "Quaternion row (w,x,y,z); 3 by 3 rotation matrix in row-major order, flattened to one row. Dimensionless.")
UDF(from_axis_angle, FROM_AXIS_ANGLE, axang, "Axis row (x,y,z) and angle in radians; unit quaternion row (w,x,y,z). Dimensionless.")
UDF(angle_between, ANGLE_BETWEEN, qpair, "Two quaternion rows (w,x,y,z); the rotation angle between them as a number in radians.")
UDF(slerp, SLERP, slerp, "Two quaternion rows (w,x,y,z) and t from 0 to 1 (unitless); quaternion row on the shortest arc.")
UDF(interval_mul, INTERVAL_MUL, ivmul, "Signature gammas and two interval rows [lo,hi,lo,hi,...], one pair per part; result row of pairs that holds the product of all points, in the product of the units.")
UDF(interval_inverse, INTERVAL_INVERSE, ivinv, "Signature gammas and an interval row [lo,hi,...]; result row of pairs (inverse of the unit). #NUM! if the norm interval holds 0.")
UDF(interval_norm, INTERVAL_NORM, ivnorm, "Signature gammas and an interval row [lo,hi,...]; one pair [lo,hi] (square of the unit).")
UDF(big_ratio_normalize, BIG_RATIO_NORMALIZE, bigone, "Text 'p/q' or 'p' of any length; text in lowest terms. Unit of the input.")
UDF(big_ratio_quotient, BIG_RATIO_QUOTIENT, bigtwo, "Two texts 'p/q' or 'p'; the exact quotient x/y as text. #NUM! if y is 0. Unit x over unit y.")
