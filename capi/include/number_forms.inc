/* @generated number forms */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
/* Number form of rm_algebras_cd_mul. */
int32_t rm_algebras_cd_mul_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cd_conj. */
int32_t rm_algebras_cd_conj_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cd_norm. */
int32_t rm_algebras_cd_norm_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cd_norm. */
int32_t rm_algebras_cd_norm_ratio(const int8_t *sig, size_t sig_len, const rm_ratio *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cd_norm. */
int32_t rm_algebras_cd_norm_i64(const int8_t *sig, size_t sig_len, const int64_t *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_inverse. */
int32_t rm_algebras_division_inverse_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_div_right. */
int32_t rm_algebras_division_div_right_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_div_left. */
int32_t rm_algebras_division_div_left_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_commutator. */
int32_t rm_algebras_division_commutator_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_associator. */
int32_t rm_algebras_division_associator_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, const float *b, size_t b_len, const float *c, size_t c_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_moufang_left. */
int32_t rm_algebras_division_moufang_left_f32(const int8_t *sig, size_t sig_len, const float *x, size_t x_len, const float *y, size_t y_len, const float *z, size_t z_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_moufang_right. */
int32_t rm_algebras_division_moufang_right_f32(const int8_t *sig, size_t sig_len, const float *x, size_t x_len, const float *y, size_t y_len, const float *z, size_t z_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_division_moufang_middle. */
int32_t rm_algebras_division_moufang_middle_f32(const int8_t *sig, size_t sig_len, const float *x, size_t x_len, const float *y, size_t y_len, const float *z, size_t z_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_sin. */
int32_t rm_algebras_dual_sin_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_cos. */
int32_t rm_algebras_dual_cos_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_tan. */
int32_t rm_algebras_dual_tan_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_sinh. */
int32_t rm_algebras_dual_sinh_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_cosh. */
int32_t rm_algebras_dual_cosh_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_tanh. */
int32_t rm_algebras_dual_tanh_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_atan. */
int32_t rm_algebras_dual_atan_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_sqrt. */
int32_t rm_algebras_dual_sqrt_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_powf. */
int32_t rm_algebras_dual_powf_f32(const float *x, size_t x_len, float p, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_powf. */
int32_t rm_algebras_dual_powf_ratio(const rm_ratio *x, size_t x_len, rm_ratio p, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_powf. */
int32_t rm_algebras_dual_powf_i64(const int64_t *x, size_t x_len, int64_t p, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_asin. */
int32_t rm_algebras_dual_asin_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_acos. */
int32_t rm_algebras_dual_acos_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_asinh. */
int32_t rm_algebras_dual_asinh_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_acosh. */
int32_t rm_algebras_dual_acosh_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_atanh. */
int32_t rm_algebras_dual_atanh_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_exp_m1. */
int32_t rm_algebras_dual_exp_m1_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_dual_ln_1p. */
int32_t rm_algebras_dual_ln_1p_f32(const float *x, size_t x_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_exp. */
int32_t rm_algebras_exp_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_ln. */
int32_t rm_algebras_ln_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_powf. */
int32_t rm_algebras_powf_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float p, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_sin. */
int32_t rm_algebras_sin_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cos. */
int32_t rm_algebras_cos_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_sinh. */
int32_t rm_algebras_sinh_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cosh. */
int32_t rm_algebras_cosh_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_quaternion_mul. */
int32_t rm_algebras_quaternion_mul_f32(const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_octonion_mul. */
int32_t rm_algebras_octonion_mul_f32(const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_octonion_mul. */
int32_t rm_algebras_split_octonion_mul_f32(const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_norm_large. */
int32_t rm_algebras_norm_large_ratio(const int8_t *gammas, size_t gammas_len, const rm_ratio *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_norm_large. */
int32_t rm_algebras_norm_large_i64(const int8_t *gammas, size_t gammas_len, const int64_t *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_left_mul_matrix. */
int32_t rm_algebras_left_mul_matrix_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_right_mul_matrix. */
int32_t rm_algebras_right_mul_matrix_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_cross7. */
int32_t rm_algebras_cross7_f32(const float *u, const float *v, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_is_zero_divisor_pair. */
int32_t rm_algebras_is_zero_divisor_pair_f32(const int8_t *sig, size_t sig_len, const float *a, size_t a_len, const float *b, size_t b_len, int32_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_is_zero_divisor_pair. */
int32_t rm_algebras_is_zero_divisor_pair_ratio(const int8_t *sig, size_t sig_len, const rm_ratio *a, size_t a_len, const rm_ratio *b, size_t b_len, int32_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_is_zero_divisor_pair. */
int32_t rm_algebras_is_zero_divisor_pair_i64(const int8_t *sig, size_t sig_len, const int64_t *a, size_t a_len, const int64_t *b, size_t b_len, int32_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_derivation_matrix. */
int32_t rm_algebras_derivation_matrix_f32(const float *a, const float *b, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_is_derivation. */
int32_t rm_algebras_is_derivation_f32(const float *m, int32_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_derivation_defect. */
int32_t rm_algebras_derivation_defect_f32(const float *m, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_is_automorphism. */
int32_t rm_algebras_is_automorphism_f32(const float *m, int32_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_automorphism_defect. */
int32_t rm_algebras_automorphism_defect_f32(const float *m, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_derivation_basis. */
int32_t rm_algebras_derivation_basis_f32(float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_automorphism_from_triple. */
int32_t rm_algebras_automorphism_from_triple_f32(const float *u, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_automorphism_from_triple_float. */
int32_t rm_algebras_automorphism_from_triple_float_f32(const float *u, float tol, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_automorphism_from_triple_float. */
int32_t rm_algebras_automorphism_from_triple_float_ratio(const rm_ratio *u, rm_ratio tol, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_automorphism_from_triple_float. */
int32_t rm_algebras_automorphism_from_triple_float_i64(const int64_t *u, int64_t tol, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_triality_matrices. */
int32_t rm_algebras_triality_matrices_f32(const float *u, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_triality_identity_holds. */
int32_t rm_algebras_triality_identity_holds_f32(const float *u, const float *x, const float *y, int32_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_rotate. */
int32_t rm_algebras_rotate_f32(const float *q, const float *v, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_rotation_to_matrix. */
int32_t rm_algebras_rotation_to_matrix_f32(const float *q, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_rotation_from_matrix. */
int32_t rm_algebras_rotation_from_matrix_f32(const float *matrix, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_from_axis_angle. */
int32_t rm_algebras_from_axis_angle_f32(const float *axis, float angle, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_from_axis_angle. */
int32_t rm_algebras_from_axis_angle_ratio(const rm_ratio *axis, rm_ratio angle, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_from_axis_angle. */
int32_t rm_algebras_from_axis_angle_i64(const int64_t *axis, int64_t angle, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_from_rotation_vector. */
int32_t rm_algebras_from_rotation_vector_f32(const float *vector, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_to_rotation_vector. */
int32_t rm_algebras_to_rotation_vector_f32(const float *q, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_from_euler. */
int32_t rm_algebras_from_euler_f32(const float *angles, int32_t order, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_to_euler. */
int32_t rm_algebras_to_euler_f32(const float *q, int32_t order, float *angles, int32_t *gimbal, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_angle_between. */
int32_t rm_algebras_angle_between_f32(const float *a, const float *b, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_slerp. */
int32_t rm_algebras_slerp_f32(const float *a, const float *b, float t, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_slerp. */
int32_t rm_algebras_slerp_ratio(const rm_ratio *a, const rm_ratio *b, rm_ratio t, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_slerp. */
int32_t rm_algebras_slerp_i64(const int64_t *a, const int64_t *b, int64_t t, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_compose_u. */
int32_t rm_algebras_compose_u_f32(const float *a, const float *ca, const float *b, const float *cb, float *out, float *cov_out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_inverse_rotation_u. */
int32_t rm_algebras_inverse_rotation_u_f32(const float *q, const float *cq, float *out, float *cov_out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_polar. */
int32_t rm_algebras_split_polar_f32(const float *z, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_from_polar. */
int32_t rm_algebras_split_from_polar_f32(float rho, float phi, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_from_polar. */
int32_t rm_algebras_split_from_polar_ratio(rm_ratio rho, rm_ratio phi, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_from_polar. */
int32_t rm_algebras_split_from_polar_i64(int64_t rho, int64_t phi, double *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_to_null_basis. */
int32_t rm_algebras_to_null_basis_f32(const float *z, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_from_null_basis. */
int32_t rm_algebras_from_null_basis_f32(const float *p, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_sqrt. */
int32_t rm_algebras_split_sqrt_f32(const float *z, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_sin. */
int32_t rm_algebras_split_sin_f32(const float *z, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_cos. */
int32_t rm_algebras_split_cos_f32(const float *z, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_quaternion_to_matrix. */
int32_t rm_algebras_split_quaternion_to_matrix_f32(const float *q, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_quaternion_from_matrix. */
int32_t rm_algebras_split_quaternion_from_matrix_f32(const float *m, float *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_split_quaternion_kind. */
int32_t rm_algebras_split_quaternion_kind_f32(const float *q, int8_t *out, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_annihilator_angles. */
int32_t rm_algebras_annihilator_angles_f32(const float *v, size_t v_len, const float *u, size_t u_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Number form of rm_algebras_zero_divisor_from_octonions. */
int32_t rm_algebras_zero_divisor_from_octonions_f32(const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
