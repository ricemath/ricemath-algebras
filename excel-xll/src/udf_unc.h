/* Fourth UDF list: forms with an uncertainty. C export suffix, Excel id, call shape, function help.
 * The result row is value cells, standard deviation cells and a text note. */
#ifndef TYPE_unc4
#define TYPE_unc4 "QQQQQ$"
#define TYPE_unc2 "QQQ$"
#define TYPE_unc5 "QQQQQQ$"
#endif
UDF(rotate_u, ROTATE_U, unc4, "Quaternion row (w,x,y,z) with 3 standard deviations (radians), vector row (x,y,z) with 3 standard deviations; row of the vector, its 3 standard deviations and a note.")
UDF(compose_u, COMPOSE_U, unc4, "Two quaternion rows (w,x,y,z), each with 3 standard deviations (radians); row of the product, its 3 standard deviations and a note.")
UDF(inverse_rotation_u, INVERSE_ROTATION_U, unc2, "Quaternion row (w,x,y,z) with 3 standard deviations (radians); row of the inverse, its 3 standard deviations and a note.")
UDF(mul_u, MUL_U, unc5, "Signature gammas, then element rows a and b, each with one standard deviation per coefficient; row of the product, its standard deviations and a note.")
UDF(div_right_u, DIV_RIGHT_U, unc5, "Signature gammas, then element rows a and b, each with one standard deviation per coefficient; row of a times the inverse of b on the right, its standard deviations and a note.")
UDF(div_left_u, DIV_LEFT_U, unc5, "Signature gammas, then element rows a and b, each with one standard deviation per coefficient; row of the inverse of b times a, its standard deviations and a note.")
