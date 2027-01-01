# Language coverage

Each language package should have the same functions as the C header. When a function is not in a
language, it is in tools/language_gaps/LANGUAGE.txt until someone writes it.
Each file starts with a comment and lists function names in sorted order. A language with no gaps
has no file; the folder has no `.d` suffix and is not joined by tools/parts.py. A function that a
language cannot have, or has with another name, is in the table below with the reason.
The table records established names, technical exceptions, and number forms whose
language bindings have separate tasks.
The Excel Office.js add-in delegates arithmetic to the wasm wrapper. Its export exclusions below
describe that boundary; they do not imply that a worksheet cannot display a vector or a matrix.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
| --- | --- | --- |
| ada | angle_between_f32 | the forms of this language come with its own task |
| ada | annihilator_angles_f32 | the forms of this language come with its own task |
| ada | automorphism_defect_f32 | the forms of this language come with its own task |
| ada | automorphism_from_triple_f32 | the forms of this language come with its own task |
| ada | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| ada | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| ada | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| ada | cd_conj_f32 | the forms of this language come with its own task |
| ada | cd_mul_f32 | the forms of this language come with its own task |
| ada | cd_norm_f32 | the forms of this language come with its own task |
| ada | cd_norm_i64 | the forms of this language come with its own task |
| ada | cd_norm_ratio | the forms of this language come with its own task |
| ada | compose_u_f32 | the forms of this language come with its own task |
| ada | cos_f32 | the forms of this language come with its own task |
| ada | cosh_f32 | the forms of this language come with its own task |
| ada | cross7_f32 | the forms of this language come with its own task |
| ada | derivation_basis_f32 | the forms of this language come with its own task |
| ada | derivation_defect_f32 | the forms of this language come with its own task |
| ada | derivation_matrix_f32 | the forms of this language come with its own task |
| ada | division_associator_f32 | the forms of this language come with its own task |
| ada | division_commutator_f32 | the forms of this language come with its own task |
| ada | division_div_left_f32 | the forms of this language come with its own task |
| ada | division_div_right_f32 | the forms of this language come with its own task |
| ada | division_inverse_f32 | the forms of this language come with its own task |
| ada | division_moufang_left_f32 | the forms of this language come with its own task |
| ada | division_moufang_middle_f32 | the forms of this language come with its own task |
| ada | division_moufang_right_f32 | the forms of this language come with its own task |
| ada | dual_acos_f32 | the forms of this language come with its own task |
| ada | dual_acosh_f32 | the forms of this language come with its own task |
| ada | dual_asin_f32 | the forms of this language come with its own task |
| ada | dual_asinh_f32 | the forms of this language come with its own task |
| ada | dual_atan_f32 | the forms of this language come with its own task |
| ada | dual_atanh_f32 | the forms of this language come with its own task |
| ada | dual_cos_f32 | the forms of this language come with its own task |
| ada | dual_cosh_f32 | the forms of this language come with its own task |
| ada | dual_exp_m1_f32 | the forms of this language come with its own task |
| ada | dual_ln_1p_f32 | the forms of this language come with its own task |
| ada | dual_powf_f32 | the forms of this language come with its own task |
| ada | dual_powf_i64 | the forms of this language come with its own task |
| ada | dual_powf_ratio | the forms of this language come with its own task |
| ada | dual_sin_f32 | the forms of this language come with its own task |
| ada | dual_sinh_f32 | the forms of this language come with its own task |
| ada | dual_sqrt_f32 | the forms of this language come with its own task |
| ada | dual_tan_f32 | the forms of this language come with its own task |
| ada | dual_tanh_f32 | the forms of this language come with its own task |
| ada | exp_f32 | the forms of this language come with its own task |
| ada | from_axis_angle_f32 | the forms of this language come with its own task |
| ada | from_axis_angle_i64 | the forms of this language come with its own task |
| ada | from_axis_angle_ratio | the forms of this language come with its own task |
| ada | from_euler_f32 | the forms of this language come with its own task |
| ada | from_null_basis_f32 | the forms of this language come with its own task |
| ada | from_rotation_vector_f32 | the forms of this language come with its own task |
| ada | inverse_rotation_u_f32 | the forms of this language come with its own task |
| ada | is_automorphism_f32 | the forms of this language come with its own task |
| ada | is_derivation_f32 | the forms of this language come with its own task |
| ada | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| ada | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| ada | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| ada | left_mul_matrix_f32 | the forms of this language come with its own task |
| ada | ln_f32 | the forms of this language come with its own task |
| ada | mul_f32 | the forms of this language come with its own task |
| ada | norm_large_i64 | the forms of this language come with its own task |
| ada | norm_large_ratio | the forms of this language come with its own task |
| ada | powf_f32 | the forms of this language come with its own task |
| ada | quaternion_mul_f32 | the forms of this language come with its own task |
| ada | right_mul_matrix_f32 | the forms of this language come with its own task |
| ada | rotate_f32 | the forms of this language come with its own task |
| ada | rotation_from_matrix_f32 | the forms of this language come with its own task |
| ada | rotation_to_matrix_f32 | the forms of this language come with its own task |
| ada | sin_f32 | the forms of this language come with its own task |
| ada | sinh_f32 | the forms of this language come with its own task |
| ada | slerp_f32 | the forms of this language come with its own task |
| ada | slerp_i64 | the forms of this language come with its own task |
| ada | slerp_ratio | the forms of this language come with its own task |
| ada | split_cos_f32 | the forms of this language come with its own task |
| ada | split_from_polar_f32 | the forms of this language come with its own task |
| ada | split_from_polar_i64 | the forms of this language come with its own task |
| ada | split_from_polar_ratio | the forms of this language come with its own task |
| ada | split_octonion_mul_f32 | the forms of this language come with its own task |
| ada | split_polar_f32 | the forms of this language come with its own task |
| ada | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| ada | split_quaternion_kind_f32 | the forms of this language come with its own task |
| ada | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| ada | split_sin_f32 | the forms of this language come with its own task |
| ada | split_sqrt_f32 | the forms of this language come with its own task |
| ada | to_euler_f32 | the forms of this language come with its own task |
| ada | to_null_basis_f32 | the forms of this language come with its own task |
| ada | to_rotation_vector_f32 | the forms of this language come with its own task |
| ada | triality_identity_holds_f32 | the forms of this language come with its own task |
| ada | triality_matrices_f32 | the forms of this language come with its own task |
| ada | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| cobol | angle_between_f32 | the forms of this language come with its own task |
| cobol | annihilator_angles_f32 | the forms of this language come with its own task |
| cobol | automorphism_defect_f32 | the forms of this language come with its own task |
| cobol | automorphism_from_triple_f32 | the forms of this language come with its own task |
| cobol | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| cobol | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| cobol | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| cobol | cd_conj_f32 | the forms of this language come with its own task |
| cobol | cd_mul_f32 | the forms of this language come with its own task |
| cobol | cd_norm_f32 | the forms of this language come with its own task |
| cobol | cd_norm_i64 | the forms of this language come with its own task |
| cobol | cd_norm_ratio | the forms of this language come with its own task |
| cobol | compose_u_f32 | the forms of this language come with its own task |
| cobol | cos_f32 | the forms of this language come with its own task |
| cobol | cosh_f32 | the forms of this language come with its own task |
| cobol | cross7_f32 | the forms of this language come with its own task |
| cobol | derivation_basis_f32 | the forms of this language come with its own task |
| cobol | derivation_defect_f32 | the forms of this language come with its own task |
| cobol | derivation_matrix_f32 | the forms of this language come with its own task |
| cobol | division_associator_f32 | the forms of this language come with its own task |
| cobol | division_commutator_f32 | the forms of this language come with its own task |
| cobol | division_div_left_f32 | the forms of this language come with its own task |
| cobol | division_div_right_f32 | the forms of this language come with its own task |
| cobol | division_inverse_f32 | the forms of this language come with its own task |
| cobol | division_moufang_left_f32 | the forms of this language come with its own task |
| cobol | division_moufang_middle_f32 | the forms of this language come with its own task |
| cobol | division_moufang_right_f32 | the forms of this language come with its own task |
| cobol | dual_acos_f32 | the forms of this language come with its own task |
| cobol | dual_acosh_f32 | the forms of this language come with its own task |
| cobol | dual_asin_f32 | the forms of this language come with its own task |
| cobol | dual_asinh_f32 | the forms of this language come with its own task |
| cobol | dual_atan_f32 | the forms of this language come with its own task |
| cobol | dual_atanh_f32 | the forms of this language come with its own task |
| cobol | dual_cos_f32 | the forms of this language come with its own task |
| cobol | dual_cosh_f32 | the forms of this language come with its own task |
| cobol | dual_exp_m1_f32 | the forms of this language come with its own task |
| cobol | dual_ln_1p_f32 | the forms of this language come with its own task |
| cobol | dual_powf_f32 | the forms of this language come with its own task |
| cobol | dual_powf_i64 | the forms of this language come with its own task |
| cobol | dual_powf_ratio | the forms of this language come with its own task |
| cobol | dual_sin_f32 | the forms of this language come with its own task |
| cobol | dual_sinh_f32 | the forms of this language come with its own task |
| cobol | dual_sqrt_f32 | the forms of this language come with its own task |
| cobol | dual_tan_f32 | the forms of this language come with its own task |
| cobol | dual_tanh_f32 | the forms of this language come with its own task |
| cobol | exp_f32 | the forms of this language come with its own task |
| cobol | from_axis_angle_f32 | the forms of this language come with its own task |
| cobol | from_axis_angle_i64 | the forms of this language come with its own task |
| cobol | from_axis_angle_ratio | the forms of this language come with its own task |
| cobol | from_euler_f32 | the forms of this language come with its own task |
| cobol | from_null_basis_f32 | the forms of this language come with its own task |
| cobol | from_rotation_vector_f32 | the forms of this language come with its own task |
| cobol | inverse_rotation_u_f32 | the forms of this language come with its own task |
| cobol | is_automorphism_f32 | the forms of this language come with its own task |
| cobol | is_derivation_f32 | the forms of this language come with its own task |
| cobol | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| cobol | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| cobol | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| cobol | left_mul_matrix_f32 | the forms of this language come with its own task |
| cobol | ln_f32 | the forms of this language come with its own task |
| cobol | mul_f32 | the forms of this language come with its own task |
| cobol | norm_large_i64 | the forms of this language come with its own task |
| cobol | norm_large_ratio | the forms of this language come with its own task |
| cobol | powf_f32 | the forms of this language come with its own task |
| cobol | quaternion_mul_f32 | the forms of this language come with its own task |
| cobol | right_mul_matrix_f32 | the forms of this language come with its own task |
| cobol | rotate_f32 | the forms of this language come with its own task |
| cobol | rotation_from_matrix_f32 | the forms of this language come with its own task |
| cobol | rotation_to_matrix_f32 | the forms of this language come with its own task |
| cobol | sin_f32 | the forms of this language come with its own task |
| cobol | sinh_f32 | the forms of this language come with its own task |
| cobol | slerp_f32 | the forms of this language come with its own task |
| cobol | slerp_i64 | the forms of this language come with its own task |
| cobol | slerp_ratio | the forms of this language come with its own task |
| cobol | split_cos_f32 | the forms of this language come with its own task |
| cobol | split_from_polar_f32 | the forms of this language come with its own task |
| cobol | split_from_polar_i64 | the forms of this language come with its own task |
| cobol | split_from_polar_ratio | the forms of this language come with its own task |
| cobol | split_octonion_mul_f32 | the forms of this language come with its own task |
| cobol | split_polar_f32 | the forms of this language come with its own task |
| cobol | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| cobol | split_quaternion_kind_f32 | the forms of this language come with its own task |
| cobol | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| cobol | split_sin_f32 | the forms of this language come with its own task |
| cobol | split_sqrt_f32 | the forms of this language come with its own task |
| cobol | to_euler_f32 | the forms of this language come with its own task |
| cobol | to_null_basis_f32 | the forms of this language come with its own task |
| cobol | to_rotation_vector_f32 | the forms of this language come with its own task |
| cobol | triality_identity_holds_f32 | the forms of this language come with its own task |
| cobol | triality_matrices_f32 | the forms of this language come with its own task |
| cobol | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| csharp | angle_between_f32 | the forms of this language come with its own task |
| csharp | annihilator_angles_f32 | the forms of this language come with its own task |
| csharp | automorphism_defect_f32 | the forms of this language come with its own task |
| csharp | automorphism_from_triple_f32 | the forms of this language come with its own task |
| csharp | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| csharp | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| csharp | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| csharp | cd_conj_f32 | the forms of this language come with its own task |
| csharp | cd_mul_f32 | the forms of this language come with its own task |
| csharp | cd_norm_f32 | the forms of this language come with its own task |
| csharp | cd_norm_i64 | the forms of this language come with its own task |
| csharp | cd_norm_ratio | the forms of this language come with its own task |
| csharp | compose_u_f32 | the forms of this language come with its own task |
| csharp | cos_f32 | the forms of this language come with its own task |
| csharp | cosh_f32 | the forms of this language come with its own task |
| csharp | cross7_f32 | the forms of this language come with its own task |
| csharp | derivation_basis_f32 | the forms of this language come with its own task |
| csharp | derivation_defect_f32 | the forms of this language come with its own task |
| csharp | derivation_matrix_f32 | the forms of this language come with its own task |
| csharp | division_associator_f32 | the forms of this language come with its own task |
| csharp | division_commutator_f32 | the forms of this language come with its own task |
| csharp | division_div_left_f32 | the forms of this language come with its own task |
| csharp | division_div_right_f32 | the forms of this language come with its own task |
| csharp | division_inverse_f32 | the forms of this language come with its own task |
| csharp | division_moufang_left_f32 | the forms of this language come with its own task |
| csharp | division_moufang_middle_f32 | the forms of this language come with its own task |
| csharp | division_moufang_right_f32 | the forms of this language come with its own task |
| csharp | dual_acos_f32 | the forms of this language come with its own task |
| csharp | dual_acosh_f32 | the forms of this language come with its own task |
| csharp | dual_asin_f32 | the forms of this language come with its own task |
| csharp | dual_asinh_f32 | the forms of this language come with its own task |
| csharp | dual_atan_f32 | the forms of this language come with its own task |
| csharp | dual_atanh_f32 | the forms of this language come with its own task |
| csharp | dual_cos_f32 | the forms of this language come with its own task |
| csharp | dual_cosh_f32 | the forms of this language come with its own task |
| csharp | dual_exp_m1_f32 | the forms of this language come with its own task |
| csharp | dual_ln_1p_f32 | the forms of this language come with its own task |
| csharp | dual_powf_f32 | the forms of this language come with its own task |
| csharp | dual_powf_i64 | the forms of this language come with its own task |
| csharp | dual_powf_ratio | the forms of this language come with its own task |
| csharp | dual_sin_f32 | the forms of this language come with its own task |
| csharp | dual_sinh_f32 | the forms of this language come with its own task |
| csharp | dual_sqrt_f32 | the forms of this language come with its own task |
| csharp | dual_tan_f32 | the forms of this language come with its own task |
| csharp | dual_tanh_f32 | the forms of this language come with its own task |
| csharp | exp_f32 | the forms of this language come with its own task |
| csharp | from_axis_angle_f32 | the forms of this language come with its own task |
| csharp | from_axis_angle_i64 | the forms of this language come with its own task |
| csharp | from_axis_angle_ratio | the forms of this language come with its own task |
| csharp | from_euler_f32 | the forms of this language come with its own task |
| csharp | from_null_basis_f32 | the forms of this language come with its own task |
| csharp | from_rotation_vector_f32 | the forms of this language come with its own task |
| csharp | inverse_rotation_u_f32 | the forms of this language come with its own task |
| csharp | is_automorphism_f32 | the forms of this language come with its own task |
| csharp | is_derivation_f32 | the forms of this language come with its own task |
| csharp | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| csharp | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| csharp | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| csharp | left_mul_matrix_f32 | the forms of this language come with its own task |
| csharp | ln_f32 | the forms of this language come with its own task |
| csharp | mul_f32 | the forms of this language come with its own task |
| csharp | norm_large_i64 | the forms of this language come with its own task |
| csharp | norm_large_ratio | the forms of this language come with its own task |
| csharp | powf_f32 | the forms of this language come with its own task |
| csharp | quaternion_mul_f32 | the forms of this language come with its own task |
| csharp | right_mul_matrix_f32 | the forms of this language come with its own task |
| csharp | rotate_f32 | the forms of this language come with its own task |
| csharp | rotation_from_matrix_f32 | the forms of this language come with its own task |
| csharp | rotation_to_matrix_f32 | the forms of this language come with its own task |
| csharp | sin_f32 | the forms of this language come with its own task |
| csharp | sinh_f32 | the forms of this language come with its own task |
| csharp | slerp_f32 | the forms of this language come with its own task |
| csharp | slerp_i64 | the forms of this language come with its own task |
| csharp | slerp_ratio | the forms of this language come with its own task |
| csharp | split_cos_f32 | the forms of this language come with its own task |
| csharp | split_from_polar_f32 | the forms of this language come with its own task |
| csharp | split_from_polar_i64 | the forms of this language come with its own task |
| csharp | split_from_polar_ratio | the forms of this language come with its own task |
| csharp | split_octonion_mul_f32 | the forms of this language come with its own task |
| csharp | split_polar_f32 | the forms of this language come with its own task |
| csharp | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| csharp | split_quaternion_kind_f32 | the forms of this language come with its own task |
| csharp | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| csharp | split_sin_f32 | the forms of this language come with its own task |
| csharp | split_sqrt_f32 | the forms of this language come with its own task |
| csharp | to_euler_f32 | the forms of this language come with its own task |
| csharp | to_null_basis_f32 | the forms of this language come with its own task |
| csharp | to_rotation_vector_f32 | the forms of this language come with its own task |
| csharp | triality_identity_holds_f32 | the forms of this language come with its own task |
| csharp | triality_matrices_f32 | the forms of this language come with its own task |
| csharp | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| ada | associator_interval | the name is Interval.Interval_Associator |
| ada | automorphism_from_triple_float | the name is Octonion_Symmetry_Float.Symmetry.Automorphism_From_Triple |
| ada | cd_conj | the name is Cd.Conj |
| ada | cd_mul | the name is Cd.Mul |
| ada | cd_norm | the name is Cd.Norm |
| ada | conj_interval | the name is Interval.Interval_Conj |
| ada | conj_large | the name is Large.Conj |
| ada | division_associator | the name is Division.Associator |
| ada | division_commutator | the name is Division.Commutator |
| ada | division_div_left | the name is Division.Div_Left |
| ada | division_div_right | the name is Division.Div_Right |
| ada | division_inverse | the name is Division.Inverse |
| ada | division_moufang_left | the name is Division.Moufang_Left |
| ada | division_moufang_middle | the name is Division.Moufang_Middle |
| ada | division_moufang_right | the name is Division.Moufang_Right |
| ada | evaluate_interval | the name is Interval.Interval_Evaluate |
| ada | large_fast_multiplication_count | the name is Large.Fast_Multiplication_Count |
| ada | large_multiplication_count | the name is Large.Multiplication_Count |
| ada | mul_large | the name is Large.Mul |
| ada | mul_large_direct | the name is Large.Mul_Direct |
| ada | mul_large_fast | the name is Large.Mul_Fast |
| ada | norm_large | the name is Large.Norm |
| ada | product_all_orders_interval | the name is Interval.Interval_Product_All_Orders |
| ada | quaternion_mul | the name is Cd.Mul with the signature Signatures.Quaternion |
| ada | ratio_inverse | the name is Exact.Inverse |
| ada | ratio_new | the name is Exact.New_Ratio |
| ada | split_octonion_mul | the name is Cd.Mul with the signature Signatures.Split_Octonion |
| ada | split_quaternion_from_matrix | the name is Split_Quaternion.From_Matrix |
| ada | split_quaternion_kind | the name is Split_Quaternion.Kind |
| ada | split_quaternion_to_matrix | the name is Split_Quaternion.To_Matrix |
| ada | zero_divisor_work_len | the name is Zero_Divisors.Work_Len |
| excel | angle_between | the add-in calls only the wasm module and the module exports no angle function; a quaternion pair needs the module export first |
| excel | angle_between_f32 | the forms of this language come with its own task |
| excel | annihilator_angles_f32 | the forms of this language come with its own task |
| excel | automorphism_defect_f32 | the forms of this language come with its own task |
| excel | automorphism_from_triple_f32 | the forms of this language come with its own task |
| excel | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| excel | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| excel | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| excel | big_ratio_normalize | the wasm wrapper exports no big ratio type; its numeric wire and the add-in's number ranges cannot preserve arbitrary-size integers exactly |
| excel | big_ratio_quotient | the wasm wrapper exports no big ratio type; its numeric wire and the add-in's number ranges cannot preserve arbitrary-size integers exactly |
| excel | bracketing_length | the wasm module exports no length function for bracketings; the add-in calls only the wasm module |
| excel | cd_conj_f32 | the forms of this language come with its own task |
| excel | cd_mul_f32 | the forms of this language come with its own task |
| excel | cd_norm_f32 | the forms of this language come with its own task |
| excel | cd_norm_i64 | the forms of this language come with its own task |
| excel | cd_norm_ratio | the forms of this language come with its own task |
| excel | compose_u_f32 | the forms of this language come with its own task |
| excel | cos_f32 | the forms of this language come with its own task |
| excel | cosh_f32 | the forms of this language come with its own task |
| excel | cross7_f32 | the forms of this language come with its own task |
| excel | derivation_basis_f32 | the forms of this language come with its own task |
| excel | derivation_defect_f32 | the forms of this language come with its own task |
| excel | derivation_matrix_f32 | the forms of this language come with its own task |
| excel | division_associator_f32 | the forms of this language come with its own task |
| excel | division_commutator_f32 | the forms of this language come with its own task |
| excel | division_div_left_f32 | the forms of this language come with its own task |
| excel | division_div_right_f32 | the forms of this language come with its own task |
| excel | division_inverse_f32 | the forms of this language come with its own task |
| excel | division_moufang_left_f32 | the forms of this language come with its own task |
| excel | division_moufang_middle_f32 | the forms of this language come with its own task |
| excel | division_moufang_right_f32 | the forms of this language come with its own task |
| excel | dual_acos_f32 | the forms of this language come with its own task |
| excel | dual_acosh_f32 | the forms of this language come with its own task |
| excel | dual_asin_f32 | the forms of this language come with its own task |
| excel | dual_asinh_f32 | the forms of this language come with its own task |
| excel | dual_atan_f32 | the forms of this language come with its own task |
| excel | dual_atanh_f32 | the forms of this language come with its own task |
| excel | dual_cos_f32 | the forms of this language come with its own task |
| excel | dual_cosh_f32 | the forms of this language come with its own task |
| excel | dual_exp_m1_f32 | the forms of this language come with its own task |
| excel | dual_ln_1p_f32 | the forms of this language come with its own task |
| excel | dual_powf_f32 | the forms of this language come with its own task |
| excel | dual_powf_i64 | the forms of this language come with its own task |
| excel | dual_powf_ratio | the forms of this language come with its own task |
| excel | dual_sin_f32 | the forms of this language come with its own task |
| excel | dual_sinh_f32 | the forms of this language come with its own task |
| excel | dual_sqrt_f32 | the forms of this language come with its own task |
| excel | dual_tan_f32 | the forms of this language come with its own task |
| excel | dual_tanh_f32 | the forms of this language come with its own task |
| excel | exp_f32 | the forms of this language come with its own task |
| excel | from_axis_angle | the wasm module exports no axis-angle constructor; the add-in calls only the wasm module |
| excel | from_axis_angle_f32 | the forms of this language come with its own task |
| excel | from_axis_angle_i64 | the forms of this language come with its own task |
| excel | from_axis_angle_ratio | the forms of this language come with its own task |
| excel | from_euler_f32 | the forms of this language come with its own task |
| excel | from_null_basis_f32 | the forms of this language come with its own task |
| excel | from_rotation_vector_f32 | the forms of this language come with its own task |
| excel | interval_inverse | the wasm wrapper exports no direct interval inverse; its bracket group accepts paired bounds for expression evaluation, not interval division |
| excel | interval_mul | the wasm wrapper exports no direct interval product; the add-in evaluates interval products through evaluate_interval and its expression steps |
| excel | interval_norm | the wasm wrapper exports no direct interval norm; its bracket group accepts paired bounds for expression evaluation, not a norm operation |
| excel | inverse_rotation_u_f32 | the forms of this language come with its own task |
| excel | is_automorphism_f32 | the forms of this language come with its own task |
| excel | is_derivation_f32 | the forms of this language come with its own task |
| excel | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| excel | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| excel | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| excel | left_mul_matrix_f32 | the forms of this language come with its own task |
| excel | ln_f32 | the forms of this language come with its own task |
| excel | mul_f32 | the forms of this language come with its own task |
| excel | norm_large_i64 | the forms of this language come with its own task |
| excel | norm_large_ratio | the forms of this language come with its own task |
| excel | powf_f32 | the forms of this language come with its own task |
| excel | quaternion_mul | the name is ALGEBRAS.MUL with signature {-1,-1}; the TypeScript export is mul |
| excel | quaternion_mul_f32 | the forms of this language come with its own task |
| excel | ratio_inverse | the wasm wrapper exports no scalar ratio type; the add-in's f64 number ranges cannot preserve every 128-bit numerator and denominator exactly |
| excel | ratio_new | the wasm wrapper exports no scalar ratio type; the add-in's f64 number ranges cannot preserve every 128-bit numerator and denominator exactly |
| excel | right_mul_matrix_f32 | the forms of this language come with its own task |
| excel | rotate | the wasm module exports no vector rotation; the add-in calls only the wasm module |
| excel | rotate_f32 | the forms of this language come with its own task |
| excel | rotate_u | the wasm module exports no uncertain vector rotation; the add-in calls only the wasm module |
| excel | rotation_from_matrix_f32 | the forms of this language come with its own task |
| excel | rotation_to_matrix | the wasm module exports no rotation-to-matrix function; the add-in calls only the wasm module |
| excel | rotation_to_matrix_f32 | the forms of this language come with its own task |
| excel | sin_f32 | the forms of this language come with its own task |
| excel | sinh_f32 | the forms of this language come with its own task |
| excel | slerp | the wasm module exports no interpolation function; the add-in calls only the wasm module |
| excel | slerp_f32 | the forms of this language come with its own task |
| excel | slerp_i64 | the forms of this language come with its own task |
| excel | slerp_ratio | the forms of this language come with its own task |
| excel | split_cos_f32 | the forms of this language come with its own task |
| excel | split_from_polar_f32 | the forms of this language come with its own task |
| excel | split_from_polar_i64 | the forms of this language come with its own task |
| excel | split_from_polar_ratio | the forms of this language come with its own task |
| excel | split_octonion_mul | the name is ALGEBRAS.MUL with signature {-1,-1,1}; the TypeScript export is mul |
| excel | split_octonion_mul_f32 | the forms of this language come with its own task |
| excel | split_polar_f32 | the forms of this language come with its own task |
| excel | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| excel | split_quaternion_kind_f32 | the forms of this language come with its own task |
| excel | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| excel | split_sin_f32 | the forms of this language come with its own task |
| excel | split_sqrt_f32 | the forms of this language come with its own task |
| excel | table_product | the wasm wrapper exports no octonion table-product function; the add-in calls only the wasm wrapper |
| excel | to_euler_f32 | the forms of this language come with its own task |
| excel | to_null_basis_f32 | the forms of this language come with its own task |
| excel | to_rotation_vector_f32 | the forms of this language come with its own task |
| excel | triality_identity_holds_f32 | the forms of this language come with its own task |
| excel | triality_matrices_f32 | the forms of this language come with its own task |
| excel | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| excel-xll | angle_between_f32 | the forms of this language come with its own task |
| excel-xll | annihilator_angles_f32 | the forms of this language come with its own task |
| excel-xll | automorphism_defect_f32 | the forms of this language come with its own task |
| excel-xll | automorphism_from_triple_f32 | the forms of this language come with its own task |
| excel-xll | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| excel-xll | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| excel-xll | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| excel-xll | cd_conj_f32 | the forms of this language come with its own task |
| excel-xll | cd_mul_f32 | the forms of this language come with its own task |
| excel-xll | cd_norm_f32 | the forms of this language come with its own task |
| excel-xll | cd_norm_i64 | the forms of this language come with its own task |
| excel-xll | cd_norm_ratio | the forms of this language come with its own task |
| excel-xll | compose_u_f32 | the forms of this language come with its own task |
| excel-xll | cos_f32 | the forms of this language come with its own task |
| excel-xll | cosh_f32 | the forms of this language come with its own task |
| excel-xll | cross7_f32 | the forms of this language come with its own task |
| excel-xll | derivation_basis_f32 | the forms of this language come with its own task |
| excel-xll | derivation_defect_f32 | the forms of this language come with its own task |
| excel-xll | derivation_matrix_f32 | the forms of this language come with its own task |
| excel-xll | division_associator_f32 | the forms of this language come with its own task |
| excel-xll | division_commutator_f32 | the forms of this language come with its own task |
| excel-xll | division_div_left_f32 | the forms of this language come with its own task |
| excel-xll | division_div_right_f32 | the forms of this language come with its own task |
| excel-xll | division_inverse_f32 | the forms of this language come with its own task |
| excel-xll | division_moufang_left_f32 | the forms of this language come with its own task |
| excel-xll | division_moufang_middle_f32 | the forms of this language come with its own task |
| excel-xll | division_moufang_right_f32 | the forms of this language come with its own task |
| excel-xll | dual_acos_f32 | the forms of this language come with its own task |
| excel-xll | dual_acosh_f32 | the forms of this language come with its own task |
| excel-xll | dual_asin_f32 | the forms of this language come with its own task |
| excel-xll | dual_asinh_f32 | the forms of this language come with its own task |
| excel-xll | dual_atan_f32 | the forms of this language come with its own task |
| excel-xll | dual_atanh_f32 | the forms of this language come with its own task |
| excel-xll | dual_cos_f32 | the forms of this language come with its own task |
| excel-xll | dual_cosh_f32 | the forms of this language come with its own task |
| excel-xll | dual_exp_m1_f32 | the forms of this language come with its own task |
| excel-xll | dual_ln_1p_f32 | the forms of this language come with its own task |
| excel-xll | dual_powf_f32 | the forms of this language come with its own task |
| excel-xll | dual_powf_i64 | the forms of this language come with its own task |
| excel-xll | dual_powf_ratio | the forms of this language come with its own task |
| excel-xll | dual_sin_f32 | the forms of this language come with its own task |
| excel-xll | dual_sinh_f32 | the forms of this language come with its own task |
| excel-xll | dual_sqrt_f32 | the forms of this language come with its own task |
| excel-xll | dual_tan_f32 | the forms of this language come with its own task |
| excel-xll | dual_tanh_f32 | the forms of this language come with its own task |
| excel-xll | exp_f32 | the forms of this language come with its own task |
| excel-xll | from_axis_angle_f32 | the forms of this language come with its own task |
| excel-xll | from_axis_angle_i64 | the forms of this language come with its own task |
| excel-xll | from_axis_angle_ratio | the forms of this language come with its own task |
| excel-xll | from_euler_f32 | the forms of this language come with its own task |
| excel-xll | from_null_basis_f32 | the forms of this language come with its own task |
| excel-xll | from_rotation_vector_f32 | the forms of this language come with its own task |
| excel-xll | inverse_rotation_u_f32 | the forms of this language come with its own task |
| excel-xll | is_automorphism_f32 | the forms of this language come with its own task |
| excel-xll | is_derivation_f32 | the forms of this language come with its own task |
| excel-xll | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| excel-xll | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| excel-xll | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| excel-xll | left_mul_matrix_f32 | the forms of this language come with its own task |
| excel-xll | ln_f32 | the forms of this language come with its own task |
| excel-xll | mul_f32 | the forms of this language come with its own task |
| excel-xll | norm_large_i64 | the forms of this language come with its own task |
| excel-xll | norm_large_ratio | the forms of this language come with its own task |
| excel-xll | powf_f32 | the forms of this language come with its own task |
| excel-xll | quaternion_mul_f32 | the forms of this language come with its own task |
| excel-xll | right_mul_matrix_f32 | the forms of this language come with its own task |
| excel-xll | rotate_f32 | the forms of this language come with its own task |
| excel-xll | rotation_from_matrix_f32 | the forms of this language come with its own task |
| excel-xll | rotation_to_matrix_f32 | the forms of this language come with its own task |
| excel-xll | sin_f32 | the forms of this language come with its own task |
| excel-xll | sinh_f32 | the forms of this language come with its own task |
| excel-xll | slerp_f32 | the forms of this language come with its own task |
| excel-xll | slerp_i64 | the forms of this language come with its own task |
| excel-xll | slerp_ratio | the forms of this language come with its own task |
| excel-xll | split_cos_f32 | the forms of this language come with its own task |
| excel-xll | split_from_polar_f32 | the forms of this language come with its own task |
| excel-xll | split_from_polar_i64 | the forms of this language come with its own task |
| excel-xll | split_from_polar_ratio | the forms of this language come with its own task |
| excel-xll | split_octonion_mul_f32 | the forms of this language come with its own task |
| excel-xll | split_polar_f32 | the forms of this language come with its own task |
| excel-xll | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| excel-xll | split_quaternion_kind_f32 | the forms of this language come with its own task |
| excel-xll | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| excel-xll | split_sin_f32 | the forms of this language come with its own task |
| excel-xll | split_sqrt_f32 | the forms of this language come with its own task |
| excel-xll | to_euler_f32 | the forms of this language come with its own task |
| excel-xll | to_null_basis_f32 | the forms of this language come with its own task |
| excel-xll | to_rotation_vector_f32 | the forms of this language come with its own task |
| excel-xll | triality_identity_holds_f32 | the forms of this language come with its own task |
| excel-xll | triality_matrices_f32 | the forms of this language come with its own task |
| excel-xll | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| fortran | angle_between_f32 | the forms of this language come with its own task |
| fortran | annihilator_angles_f32 | the forms of this language come with its own task |
| fortran | automorphism_defect_f32 | the forms of this language come with its own task |
| fortran | automorphism_from_triple_f32 | the forms of this language come with its own task |
| fortran | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| fortran | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| fortran | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| fortran | cd_conj_f32 | the forms of this language come with its own task |
| fortran | cd_mul_f32 | the forms of this language come with its own task |
| fortran | cd_norm_f32 | the forms of this language come with its own task |
| fortran | cd_norm_i64 | the forms of this language come with its own task |
| fortran | cd_norm_ratio | the forms of this language come with its own task |
| fortran | compose_u_f32 | the forms of this language come with its own task |
| fortran | cos_f32 | the forms of this language come with its own task |
| fortran | cosh_f32 | the forms of this language come with its own task |
| fortran | cross7_f32 | the forms of this language come with its own task |
| fortran | derivation_basis_f32 | the forms of this language come with its own task |
| fortran | derivation_defect_f32 | the forms of this language come with its own task |
| fortran | derivation_matrix_f32 | the forms of this language come with its own task |
| fortran | division_associator_f32 | the forms of this language come with its own task |
| fortran | division_commutator_f32 | the forms of this language come with its own task |
| fortran | division_div_left_f32 | the forms of this language come with its own task |
| fortran | division_div_right_f32 | the forms of this language come with its own task |
| fortran | division_inverse_f32 | the forms of this language come with its own task |
| fortran | division_moufang_left_f32 | the forms of this language come with its own task |
| fortran | division_moufang_middle_f32 | the forms of this language come with its own task |
| fortran | division_moufang_right_f32 | the forms of this language come with its own task |
| fortran | dual_acos_f32 | the forms of this language come with its own task |
| fortran | dual_acosh_f32 | the forms of this language come with its own task |
| fortran | dual_asin_f32 | the forms of this language come with its own task |
| fortran | dual_asinh_f32 | the forms of this language come with its own task |
| fortran | dual_atan_f32 | the forms of this language come with its own task |
| fortran | dual_atanh_f32 | the forms of this language come with its own task |
| fortran | dual_cos_f32 | the forms of this language come with its own task |
| fortran | dual_cosh_f32 | the forms of this language come with its own task |
| fortran | dual_exp_m1_f32 | the forms of this language come with its own task |
| fortran | dual_ln_1p_f32 | the forms of this language come with its own task |
| fortran | dual_powf_f32 | the forms of this language come with its own task |
| fortran | dual_powf_i64 | the forms of this language come with its own task |
| fortran | dual_powf_ratio | the forms of this language come with its own task |
| fortran | dual_sin_f32 | the forms of this language come with its own task |
| fortran | dual_sinh_f32 | the forms of this language come with its own task |
| fortran | dual_sqrt_f32 | the forms of this language come with its own task |
| fortran | dual_tan_f32 | the forms of this language come with its own task |
| fortran | dual_tanh_f32 | the forms of this language come with its own task |
| fortran | exp_f32 | the forms of this language come with its own task |
| fortran | from_axis_angle_f32 | the forms of this language come with its own task |
| fortran | from_axis_angle_i64 | the forms of this language come with its own task |
| fortran | from_axis_angle_ratio | the forms of this language come with its own task |
| fortran | from_euler_f32 | the forms of this language come with its own task |
| fortran | from_null_basis_f32 | the forms of this language come with its own task |
| fortran | from_rotation_vector_f32 | the forms of this language come with its own task |
| fortran | inverse_rotation_u_f32 | the forms of this language come with its own task |
| fortran | is_automorphism_f32 | the forms of this language come with its own task |
| fortran | is_derivation_f32 | the forms of this language come with its own task |
| fortran | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| fortran | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| fortran | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| fortran | left_mul_matrix_f32 | the forms of this language come with its own task |
| fortran | ln_f32 | the forms of this language come with its own task |
| fortran | mul_f32 | the forms of this language come with its own task |
| fortran | norm_large_i64 | the forms of this language come with its own task |
| fortran | norm_large_ratio | the forms of this language come with its own task |
| fortran | powf_f32 | the forms of this language come with its own task |
| fortran | quaternion_mul_f32 | the forms of this language come with its own task |
| fortran | right_mul_matrix_f32 | the forms of this language come with its own task |
| fortran | rotate_f32 | the forms of this language come with its own task |
| fortran | rotation_from_matrix_f32 | the forms of this language come with its own task |
| fortran | rotation_to_matrix_f32 | the forms of this language come with its own task |
| fortran | sin_f32 | the forms of this language come with its own task |
| fortran | sinh_f32 | the forms of this language come with its own task |
| fortran | slerp_f32 | the forms of this language come with its own task |
| fortran | slerp_i64 | the forms of this language come with its own task |
| fortran | slerp_ratio | the forms of this language come with its own task |
| fortran | split_cos_f32 | the forms of this language come with its own task |
| fortran | split_from_polar_f32 | the forms of this language come with its own task |
| fortran | split_from_polar_i64 | the forms of this language come with its own task |
| fortran | split_from_polar_ratio | the forms of this language come with its own task |
| fortran | split_octonion_mul_f32 | the forms of this language come with its own task |
| fortran | split_polar_f32 | the forms of this language come with its own task |
| fortran | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| fortran | split_quaternion_kind_f32 | the forms of this language come with its own task |
| fortran | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| fortran | split_sin_f32 | the forms of this language come with its own task |
| fortran | split_sqrt_f32 | the forms of this language come with its own task |
| fortran | to_euler_f32 | the forms of this language come with its own task |
| fortran | to_null_basis_f32 | the forms of this language come with its own task |
| fortran | to_rotation_vector_f32 | the forms of this language come with its own task |
| fortran | triality_identity_holds_f32 | the forms of this language come with its own task |
| fortran | triality_matrices_f32 | the forms of this language come with its own task |
| fortran | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| go | angle_between_f32 | the forms of this language come with its own task |
| go | annihilator_angles_f32 | the forms of this language come with its own task |
| go | associator_interval | the name is IntervalAssociator |
| go | automorphism_defect_f32 | the forms of this language come with its own task |
| go | automorphism_from_triple_f32 | the forms of this language come with its own task |
| go | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| go | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| go | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| go | big_ratio_normalize | the name is NewBigRatio |
| go | big_ratio_quotient | the name is BigRatio.ExactDiv |
| go | cd_conj | the name is Conj |
| go | cd_conj_f32 | the forms of this language come with its own task |
| go | cd_mul | the name is Mul |
| go | cd_mul_f32 | the forms of this language come with its own task |
| go | cd_norm | the name is Norm |
| go | cd_norm_f32 | the forms of this language come with its own task |
| go | cd_norm_i64 | the forms of this language come with its own task |
| go | cd_norm_ratio | the forms of this language come with its own task |
| go | compose_u_f32 | the forms of this language come with its own task |
| go | conj_interval | the name is IntervalConj |
| go | cos_f32 | the forms of this language come with its own task |
| go | cosh_f32 | the forms of this language come with its own task |
| go | cross7_f32 | the forms of this language come with its own task |
| go | derivation_basis_f32 | the forms of this language come with its own task |
| go | derivation_defect_f32 | the forms of this language come with its own task |
| go | derivation_matrix_f32 | the forms of this language come with its own task |
| go | div_rem_left | the name is HurwitzDivRemLeft and OctonionDivRemLeft |
| go | div_rem_right | the name is HurwitzDivRemRight and OctonionDivRemRight |
| go | division_associator | the name is Associator |
| go | division_associator_f32 | the forms of this language come with its own task |
| go | division_commutator | the name is Commutator |
| go | division_commutator_f32 | the forms of this language come with its own task |
| go | division_div_left | the name is DivLeft |
| go | division_div_left_f32 | the forms of this language come with its own task |
| go | division_div_right | the name is DivRight |
| go | division_div_right_f32 | the forms of this language come with its own task |
| go | division_inverse | the name is Inverse |
| go | division_inverse_f32 | the forms of this language come with its own task |
| go | division_moufang_left | the name is MoufangLeft |
| go | division_moufang_left_f32 | the forms of this language come with its own task |
| go | division_moufang_middle | the name is MoufangMiddle |
| go | division_moufang_middle_f32 | the forms of this language come with its own task |
| go | division_moufang_right | the name is MoufangRight |
| go | division_moufang_right_f32 | the forms of this language come with its own task |
| go | dual_acos_f32 | the forms of this language come with its own task |
| go | dual_acosh_f32 | the forms of this language come with its own task |
| go | dual_asin_f32 | the forms of this language come with its own task |
| go | dual_asinh_f32 | the forms of this language come with its own task |
| go | dual_atan_f32 | the forms of this language come with its own task |
| go | dual_atanh_f32 | the forms of this language come with its own task |
| go | dual_cos_f32 | the forms of this language come with its own task |
| go | dual_cosh_f32 | the forms of this language come with its own task |
| go | dual_exp_m1_f32 | the forms of this language come with its own task |
| go | dual_ln_1p_f32 | the forms of this language come with its own task |
| go | dual_powf_f32 | the forms of this language come with its own task |
| go | dual_powf_i64 | the forms of this language come with its own task |
| go | dual_powf_ratio | the forms of this language come with its own task |
| go | dual_sin_f32 | the forms of this language come with its own task |
| go | dual_sinh_f32 | the forms of this language come with its own task |
| go | dual_sqrt_f32 | the forms of this language come with its own task |
| go | dual_tan_f32 | the forms of this language come with its own task |
| go | dual_tanh_f32 | the forms of this language come with its own task |
| go | evaluate_interval | the name is IntervalEvaluate |
| go | exp_f32 | the forms of this language come with its own task |
| go | for_each | the name is HurwitzForEach and OctonionForEach |
| go | from_axis_angle_f32 | the forms of this language come with its own task |
| go | from_axis_angle_i64 | the forms of this language come with its own task |
| go | from_axis_angle_ratio | the forms of this language come with its own task |
| go | from_euler_f32 | the forms of this language come with its own task |
| go | from_null_basis_f32 | the forms of this language come with its own task |
| go | from_rotation_vector_f32 | the forms of this language come with its own task |
| go | inverse_rotation_u_f32 | the forms of this language come with its own task |
| go | is_automorphism_f32 | the forms of this language come with its own task |
| go | is_derivation_f32 | the forms of this language come with its own task |
| go | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| go | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| go | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| go | left_mul_matrix_f32 | the forms of this language come with its own task |
| go | ln_f32 | the forms of this language come with its own task |
| go | mul_f32 | the forms of this language come with its own task |
| go | nearest_exact | the name is HurwitzNearestExact and OctonionNearestExact |
| go | norm_large_i64 | the forms of this language come with its own task |
| go | norm_large_ratio | the forms of this language come with its own task |
| go | powf_f32 | the forms of this language come with its own task |
| go | product_all_orders_interval | the name is IntervalProductAllOrders |
| go | quaternion_mul_f32 | the forms of this language come with its own task |
| go | ratio_inverse | the name is FractionInverse |
| go | ratio_new | the name is NewRatio |
| go | right_mul_matrix_f32 | the forms of this language come with its own task |
| go | rotate_f32 | the forms of this language come with its own task |
| go | rotation_from_matrix_f32 | the forms of this language come with its own task |
| go | rotation_to_matrix_f32 | the forms of this language come with its own task |
| go | sin_f32 | the forms of this language come with its own task |
| go | sinh_f32 | the forms of this language come with its own task |
| go | slerp_f32 | the forms of this language come with its own task |
| go | slerp_i64 | the forms of this language come with its own task |
| go | slerp_ratio | the forms of this language come with its own task |
| go | split_cos_f32 | the forms of this language come with its own task |
| go | split_from_polar_f32 | the forms of this language come with its own task |
| go | split_from_polar_i64 | the forms of this language come with its own task |
| go | split_from_polar_ratio | the forms of this language come with its own task |
| go | split_octonion_mul_f32 | the forms of this language come with its own task |
| go | split_polar_f32 | the forms of this language come with its own task |
| go | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| go | split_quaternion_kind_f32 | the forms of this language come with its own task |
| go | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| go | split_sin_f32 | the forms of this language come with its own task |
| go | split_sqrt_f32 | the forms of this language come with its own task |
| go | table_product | the name is OctonionTableProduct |
| go | to_euler_f32 | the forms of this language come with its own task |
| go | to_null_basis_f32 | the forms of this language come with its own task |
| go | to_rotation_vector_f32 | the forms of this language come with its own task |
| go | triality_identity_holds_f32 | the forms of this language come with its own task |
| go | triality_matrices_f32 | the forms of this language come with its own task |
| go | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| java | angle_between_f32 | the forms of this language come with its own task |
| java | annihilator_angles_f32 | the forms of this language come with its own task |
| java | automorphism_defect_f32 | the forms of this language come with its own task |
| java | automorphism_from_triple_f32 | the forms of this language come with its own task |
| java | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| java | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| java | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| java | cd_conj_f32 | the forms of this language come with its own task |
| java | cd_mul_f32 | the forms of this language come with its own task |
| java | cd_norm_f32 | the forms of this language come with its own task |
| java | cd_norm_i64 | the forms of this language come with its own task |
| java | cd_norm_ratio | the forms of this language come with its own task |
| java | compose_u_f32 | the forms of this language come with its own task |
| java | cos_f32 | the forms of this language come with its own task |
| java | cosh_f32 | the forms of this language come with its own task |
| java | cross7_f32 | the forms of this language come with its own task |
| java | derivation_basis_f32 | the forms of this language come with its own task |
| java | derivation_defect_f32 | the forms of this language come with its own task |
| java | derivation_matrix_f32 | the forms of this language come with its own task |
| java | division_associator_f32 | the forms of this language come with its own task |
| java | division_commutator_f32 | the forms of this language come with its own task |
| java | division_div_left_f32 | the forms of this language come with its own task |
| java | division_div_right_f32 | the forms of this language come with its own task |
| java | division_inverse_f32 | the forms of this language come with its own task |
| java | division_moufang_left_f32 | the forms of this language come with its own task |
| java | division_moufang_middle_f32 | the forms of this language come with its own task |
| java | division_moufang_right_f32 | the forms of this language come with its own task |
| java | dual_acos_f32 | the forms of this language come with its own task |
| java | dual_acosh_f32 | the forms of this language come with its own task |
| java | dual_asin_f32 | the forms of this language come with its own task |
| java | dual_asinh_f32 | the forms of this language come with its own task |
| java | dual_atan_f32 | the forms of this language come with its own task |
| java | dual_atanh_f32 | the forms of this language come with its own task |
| java | dual_cos_f32 | the forms of this language come with its own task |
| java | dual_cosh_f32 | the forms of this language come with its own task |
| java | dual_exp_m1_f32 | the forms of this language come with its own task |
| java | dual_ln_1p_f32 | the forms of this language come with its own task |
| java | dual_powf_f32 | the forms of this language come with its own task |
| java | dual_powf_i64 | the forms of this language come with its own task |
| java | dual_powf_ratio | the forms of this language come with its own task |
| java | dual_sin_f32 | the forms of this language come with its own task |
| java | dual_sinh_f32 | the forms of this language come with its own task |
| java | dual_sqrt_f32 | the forms of this language come with its own task |
| java | dual_tan_f32 | the forms of this language come with its own task |
| java | dual_tanh_f32 | the forms of this language come with its own task |
| java | exp_f32 | the forms of this language come with its own task |
| java | from_axis_angle_f32 | the forms of this language come with its own task |
| java | from_axis_angle_i64 | the forms of this language come with its own task |
| java | from_axis_angle_ratio | the forms of this language come with its own task |
| java | from_euler_f32 | the forms of this language come with its own task |
| java | from_null_basis_f32 | the forms of this language come with its own task |
| java | from_rotation_vector_f32 | the forms of this language come with its own task |
| java | inverse_rotation_u_f32 | the forms of this language come with its own task |
| java | is_automorphism_f32 | the forms of this language come with its own task |
| java | is_derivation_f32 | the forms of this language come with its own task |
| java | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| java | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| java | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| java | left_mul_matrix_f32 | the forms of this language come with its own task |
| java | ln_f32 | the forms of this language come with its own task |
| java | mul_f32 | the forms of this language come with its own task |
| java | norm_large_i64 | the forms of this language come with its own task |
| java | norm_large_ratio | the forms of this language come with its own task |
| java | powf_f32 | the forms of this language come with its own task |
| java | quaternion_mul_f32 | the forms of this language come with its own task |
| java | right_mul_matrix_f32 | the forms of this language come with its own task |
| java | rotate_f32 | the forms of this language come with its own task |
| java | rotation_from_matrix_f32 | the forms of this language come with its own task |
| java | rotation_to_matrix_f32 | the forms of this language come with its own task |
| java | sin_f32 | the forms of this language come with its own task |
| java | sinh_f32 | the forms of this language come with its own task |
| java | slerp_f32 | the forms of this language come with its own task |
| java | slerp_i64 | the forms of this language come with its own task |
| java | slerp_ratio | the forms of this language come with its own task |
| java | split_cos_f32 | the forms of this language come with its own task |
| java | split_from_polar_f32 | the forms of this language come with its own task |
| java | split_from_polar_i64 | the forms of this language come with its own task |
| java | split_from_polar_ratio | the forms of this language come with its own task |
| java | split_octonion_mul_f32 | the forms of this language come with its own task |
| java | split_polar_f32 | the forms of this language come with its own task |
| java | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| java | split_quaternion_kind_f32 | the forms of this language come with its own task |
| java | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| java | split_sin_f32 | the forms of this language come with its own task |
| java | split_sqrt_f32 | the forms of this language come with its own task |
| java | to_euler_f32 | the forms of this language come with its own task |
| java | to_null_basis_f32 | the forms of this language come with its own task |
| java | to_rotation_vector_f32 | the forms of this language come with its own task |
| java | triality_identity_holds_f32 | the forms of this language come with its own task |
| java | triality_matrices_f32 | the forms of this language come with its own task |
| java | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| matlab | angle_between_f32 | the forms of this language come with its own task |
| matlab | annihilator_angles_f32 | the forms of this language come with its own task |
| matlab | automorphism_defect_f32 | the forms of this language come with its own task |
| matlab | automorphism_from_triple_f32 | the forms of this language come with its own task |
| matlab | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| matlab | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| matlab | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| matlab | cd_conj_f32 | the forms of this language come with its own task |
| matlab | cd_mul_f32 | the forms of this language come with its own task |
| matlab | cd_norm_f32 | the forms of this language come with its own task |
| matlab | cd_norm_i64 | the forms of this language come with its own task |
| matlab | cd_norm_ratio | the forms of this language come with its own task |
| matlab | compose_u_f32 | the forms of this language come with its own task |
| matlab | cos_f32 | the forms of this language come with its own task |
| matlab | cosh_f32 | the forms of this language come with its own task |
| matlab | cross7_f32 | the forms of this language come with its own task |
| matlab | derivation_basis_f32 | the forms of this language come with its own task |
| matlab | derivation_defect_f32 | the forms of this language come with its own task |
| matlab | derivation_matrix_f32 | the forms of this language come with its own task |
| matlab | division_associator_f32 | the forms of this language come with its own task |
| matlab | division_commutator_f32 | the forms of this language come with its own task |
| matlab | division_div_left_f32 | the forms of this language come with its own task |
| matlab | division_div_right_f32 | the forms of this language come with its own task |
| matlab | division_inverse_f32 | the forms of this language come with its own task |
| matlab | division_moufang_left_f32 | the forms of this language come with its own task |
| matlab | division_moufang_middle_f32 | the forms of this language come with its own task |
| matlab | division_moufang_right_f32 | the forms of this language come with its own task |
| matlab | dual_acos_f32 | the forms of this language come with its own task |
| matlab | dual_acosh_f32 | the forms of this language come with its own task |
| matlab | dual_asin_f32 | the forms of this language come with its own task |
| matlab | dual_asinh_f32 | the forms of this language come with its own task |
| matlab | dual_atan_f32 | the forms of this language come with its own task |
| matlab | dual_atanh_f32 | the forms of this language come with its own task |
| matlab | dual_cos_f32 | the forms of this language come with its own task |
| matlab | dual_cosh_f32 | the forms of this language come with its own task |
| matlab | dual_exp_m1_f32 | the forms of this language come with its own task |
| matlab | dual_ln_1p_f32 | the forms of this language come with its own task |
| matlab | dual_powf_f32 | the forms of this language come with its own task |
| matlab | dual_powf_i64 | the forms of this language come with its own task |
| matlab | dual_powf_ratio | the forms of this language come with its own task |
| matlab | dual_sin_f32 | the forms of this language come with its own task |
| matlab | dual_sinh_f32 | the forms of this language come with its own task |
| matlab | dual_sqrt_f32 | the forms of this language come with its own task |
| matlab | dual_tan_f32 | the forms of this language come with its own task |
| matlab | dual_tanh_f32 | the forms of this language come with its own task |
| matlab | exp_f32 | the forms of this language come with its own task |
| matlab | from_axis_angle_f32 | the forms of this language come with its own task |
| matlab | from_axis_angle_i64 | the forms of this language come with its own task |
| matlab | from_axis_angle_ratio | the forms of this language come with its own task |
| matlab | from_euler_f32 | the forms of this language come with its own task |
| matlab | from_null_basis_f32 | the forms of this language come with its own task |
| matlab | from_rotation_vector_f32 | the forms of this language come with its own task |
| matlab | inverse_rotation_u_f32 | the forms of this language come with its own task |
| matlab | is_automorphism_f32 | the forms of this language come with its own task |
| matlab | is_derivation_f32 | the forms of this language come with its own task |
| matlab | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| matlab | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| matlab | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| matlab | left_mul_matrix_f32 | the forms of this language come with its own task |
| matlab | ln_f32 | the forms of this language come with its own task |
| matlab | mul_f32 | the forms of this language come with its own task |
| matlab | norm_large_i64 | the forms of this language come with its own task |
| matlab | norm_large_ratio | the forms of this language come with its own task |
| matlab | powf_f32 | the forms of this language come with its own task |
| matlab | quaternion_mul_f32 | the forms of this language come with its own task |
| matlab | right_mul_matrix_f32 | the forms of this language come with its own task |
| matlab | rotate_f32 | the forms of this language come with its own task |
| matlab | rotation_from_matrix_f32 | the forms of this language come with its own task |
| matlab | rotation_to_matrix_f32 | the forms of this language come with its own task |
| matlab | sin_f32 | the forms of this language come with its own task |
| matlab | sinh_f32 | the forms of this language come with its own task |
| matlab | slerp_f32 | the forms of this language come with its own task |
| matlab | slerp_i64 | the forms of this language come with its own task |
| matlab | slerp_ratio | the forms of this language come with its own task |
| matlab | split_cos_f32 | the forms of this language come with its own task |
| matlab | split_from_polar_f32 | the forms of this language come with its own task |
| matlab | split_from_polar_i64 | the forms of this language come with its own task |
| matlab | split_from_polar_ratio | the forms of this language come with its own task |
| matlab | split_octonion_mul_f32 | the forms of this language come with its own task |
| matlab | split_polar_f32 | the forms of this language come with its own task |
| matlab | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| matlab | split_quaternion_kind_f32 | the forms of this language come with its own task |
| matlab | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| matlab | split_sin_f32 | the forms of this language come with its own task |
| matlab | split_sqrt_f32 | the forms of this language come with its own task |
| matlab | to_euler_f32 | the forms of this language come with its own task |
| matlab | to_null_basis_f32 | the forms of this language come with its own task |
| matlab | to_rotation_vector_f32 | the forms of this language come with its own task |
| matlab | triality_identity_holds_f32 | the forms of this language come with its own task |
| matlab | triality_matrices_f32 | the forms of this language come with its own task |
| matlab | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| perl | angle_between_f32 | the forms of this language come with its own task |
| perl | annihilator_angles_f32 | the forms of this language come with its own task |
| perl | automorphism_defect_f32 | the forms of this language come with its own task |
| perl | automorphism_from_triple_f32 | the forms of this language come with its own task |
| perl | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| perl | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| perl | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| perl | big_ratio_normalize | the name is Math::RiceMath::Algebras::big_ratio |
| perl | cd_conj | the name is Math::RiceMath::Algebras::conj |
| perl | cd_conj_f32 | the forms of this language come with its own task |
| perl | cd_mul | the name is Math::RiceMath::Algebras::mul |
| perl | cd_mul_f32 | the forms of this language come with its own task |
| perl | cd_norm | the name is Math::RiceMath::Algebras::norm |
| perl | cd_norm_f32 | the forms of this language come with its own task |
| perl | cd_norm_i64 | the forms of this language come with its own task |
| perl | cd_norm_ratio | the forms of this language come with its own task |
| perl | check_expression | the name is Math::RiceMath::Algebras::Expression::expression_check |
| perl | compose_u_f32 | the forms of this language come with its own task |
| perl | cos_f32 | the forms of this language come with its own task |
| perl | cosh_f32 | the forms of this language come with its own task |
| perl | cross7_f32 | the forms of this language come with its own task |
| perl | derivation_basis_f32 | the forms of this language come with its own task |
| perl | derivation_defect_f32 | the forms of this language come with its own task |
| perl | derivation_matrix_f32 | the forms of this language come with its own task |
| perl | division_associator | the name is Math::RiceMath::Algebras::associator |
| perl | division_associator_f32 | the forms of this language come with its own task |
| perl | division_commutator | the name is Math::RiceMath::Algebras::commutator |
| perl | division_commutator_f32 | the forms of this language come with its own task |
| perl | division_div_left | the name is Math::RiceMath::Algebras::div_left |
| perl | division_div_left_f32 | the forms of this language come with its own task |
| perl | division_div_right | the name is Math::RiceMath::Algebras::div_right |
| perl | division_div_right_f32 | the forms of this language come with its own task |
| perl | division_inverse | the name is Math::RiceMath::Algebras::inverse |
| perl | division_inverse_f32 | the forms of this language come with its own task |
| perl | division_moufang_left | the name is Math::RiceMath::Algebras::moufang_left |
| perl | division_moufang_left_f32 | the forms of this language come with its own task |
| perl | division_moufang_middle | the name is Math::RiceMath::Algebras::moufang_middle |
| perl | division_moufang_middle_f32 | the forms of this language come with its own task |
| perl | division_moufang_right | the name is Math::RiceMath::Algebras::moufang_right |
| perl | division_moufang_right_f32 | the forms of this language come with its own task |
| perl | dual_acos_f32 | the forms of this language come with its own task |
| perl | dual_acosh_f32 | the forms of this language come with its own task |
| perl | dual_asin_f32 | the forms of this language come with its own task |
| perl | dual_asinh_f32 | the forms of this language come with its own task |
| perl | dual_atan_f32 | the forms of this language come with its own task |
| perl | dual_atanh_f32 | the forms of this language come with its own task |
| perl | dual_cos_f32 | the forms of this language come with its own task |
| perl | dual_cosh_f32 | the forms of this language come with its own task |
| perl | dual_exp_m1_f32 | the forms of this language come with its own task |
| perl | dual_ln_1p_f32 | the forms of this language come with its own task |
| perl | dual_powf_f32 | the forms of this language come with its own task |
| perl | dual_powf_i64 | the forms of this language come with its own task |
| perl | dual_powf_ratio | the forms of this language come with its own task |
| perl | dual_sin_f32 | the forms of this language come with its own task |
| perl | dual_sinh_f32 | the forms of this language come with its own task |
| perl | dual_sqrt_f32 | the forms of this language come with its own task |
| perl | dual_tan_f32 | the forms of this language come with its own task |
| perl | dual_tanh_f32 | the forms of this language come with its own task |
| perl | exp_f32 | the forms of this language come with its own task |
| perl | from_axis_angle_f32 | the forms of this language come with its own task |
| perl | from_axis_angle_i64 | the forms of this language come with its own task |
| perl | from_axis_angle_ratio | the forms of this language come with its own task |
| perl | from_euler_f32 | the forms of this language come with its own task |
| perl | from_null_basis_f32 | the forms of this language come with its own task |
| perl | from_rotation_vector_f32 | the forms of this language come with its own task |
| perl | interval_inverse | the name is Math::RiceMath::Algebras::Interval::inverse_interval |
| perl | interval_mul | the name is Math::RiceMath::Algebras::Interval::mul_interval |
| perl | interval_norm | the name is Math::RiceMath::Algebras::Interval::norm_interval |
| perl | inverse_rotation_u_f32 | the forms of this language come with its own task |
| perl | is_automorphism_f32 | the forms of this language come with its own task |
| perl | is_derivation_f32 | the forms of this language come with its own task |
| perl | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| perl | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| perl | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| perl | left_mul_matrix_f32 | the forms of this language come with its own task |
| perl | ln_f32 | the forms of this language come with its own task |
| perl | mul_f32 | the forms of this language come with its own task |
| perl | norm_large_i64 | the forms of this language come with its own task |
| perl | norm_large_ratio | the forms of this language come with its own task |
| perl | powf_f32 | the forms of this language come with its own task |
| perl | quaternion_mul_f32 | the forms of this language come with its own task |
| perl | ratio_new | the name is Math::RiceMath::Algebras::ratio |
| perl | right_mul_matrix_f32 | the forms of this language come with its own task |
| perl | rotate_f32 | the forms of this language come with its own task |
| perl | rotation_from_matrix_f32 | the forms of this language come with its own task |
| perl | rotation_to_matrix_f32 | the forms of this language come with its own task |
| perl | sin_f32 | the forms of this language come with its own task |
| perl | sinh_f32 | the forms of this language come with its own task |
| perl | slerp_f32 | the forms of this language come with its own task |
| perl | slerp_i64 | the forms of this language come with its own task |
| perl | slerp_ratio | the forms of this language come with its own task |
| perl | split_cos_f32 | the forms of this language come with its own task |
| perl | split_from_polar_f32 | the forms of this language come with its own task |
| perl | split_from_polar_i64 | the forms of this language come with its own task |
| perl | split_from_polar_ratio | the forms of this language come with its own task |
| perl | split_octonion_mul_f32 | the forms of this language come with its own task |
| perl | split_polar_f32 | the forms of this language come with its own task |
| perl | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| perl | split_quaternion_kind_f32 | the forms of this language come with its own task |
| perl | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| perl | split_sin_f32 | the forms of this language come with its own task |
| perl | split_sqrt_f32 | the forms of this language come with its own task |
| perl | to_euler_f32 | the forms of this language come with its own task |
| perl | to_null_basis_f32 | the forms of this language come with its own task |
| perl | to_rotation_vector_f32 | the forms of this language come with its own task |
| perl | triality_identity_holds_f32 | the forms of this language come with its own task |
| perl | triality_matrices_f32 | the forms of this language come with its own task |
| perl | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| r | angle_between_f32 | the forms of this language come with its own task |
| r | annihilator_angles_f32 | the forms of this language come with its own task |
| r | automorphism_defect_f32 | the forms of this language come with its own task |
| r | automorphism_from_triple_f32 | the forms of this language come with its own task |
| r | automorphism_from_triple_float_f32 | the forms of this language come with its own task |
| r | automorphism_from_triple_float_i64 | the forms of this language come with its own task |
| r | automorphism_from_triple_float_ratio | the forms of this language come with its own task |
| r | cd_conj_f32 | the forms of this language come with its own task |
| r | cd_mul_f32 | the forms of this language come with its own task |
| r | cd_norm_f32 | the forms of this language come with its own task |
| r | cd_norm_i64 | the forms of this language come with its own task |
| r | cd_norm_ratio | the forms of this language come with its own task |
| r | compose_u_f32 | the forms of this language come with its own task |
| r | cos_f32 | the forms of this language come with its own task |
| r | cosh_f32 | the forms of this language come with its own task |
| r | cross7_f32 | the forms of this language come with its own task |
| r | derivation_basis_f32 | the forms of this language come with its own task |
| r | derivation_defect_f32 | the forms of this language come with its own task |
| r | derivation_matrix_f32 | the forms of this language come with its own task |
| r | division_associator_f32 | the forms of this language come with its own task |
| r | division_commutator_f32 | the forms of this language come with its own task |
| r | division_div_left_f32 | the forms of this language come with its own task |
| r | division_div_right_f32 | the forms of this language come with its own task |
| r | division_inverse_f32 | the forms of this language come with its own task |
| r | division_moufang_left_f32 | the forms of this language come with its own task |
| r | division_moufang_middle_f32 | the forms of this language come with its own task |
| r | division_moufang_right_f32 | the forms of this language come with its own task |
| r | dual_acos_f32 | the forms of this language come with its own task |
| r | dual_acosh_f32 | the forms of this language come with its own task |
| r | dual_asin_f32 | the forms of this language come with its own task |
| r | dual_asinh_f32 | the forms of this language come with its own task |
| r | dual_atan_f32 | the forms of this language come with its own task |
| r | dual_atanh_f32 | the forms of this language come with its own task |
| r | dual_cos_f32 | the forms of this language come with its own task |
| r | dual_cosh_f32 | the forms of this language come with its own task |
| r | dual_exp_m1_f32 | the forms of this language come with its own task |
| r | dual_ln_1p_f32 | the forms of this language come with its own task |
| r | dual_powf_f32 | the forms of this language come with its own task |
| r | dual_powf_i64 | the forms of this language come with its own task |
| r | dual_powf_ratio | the forms of this language come with its own task |
| r | dual_sin_f32 | the forms of this language come with its own task |
| r | dual_sinh_f32 | the forms of this language come with its own task |
| r | dual_sqrt_f32 | the forms of this language come with its own task |
| r | dual_tan_f32 | the forms of this language come with its own task |
| r | dual_tanh_f32 | the forms of this language come with its own task |
| r | exp_f32 | the forms of this language come with its own task |
| r | from_axis_angle_f32 | the forms of this language come with its own task |
| r | from_axis_angle_i64 | the forms of this language come with its own task |
| r | from_axis_angle_ratio | the forms of this language come with its own task |
| r | from_euler_f32 | the forms of this language come with its own task |
| r | from_null_basis_f32 | the forms of this language come with its own task |
| r | from_rotation_vector_f32 | the forms of this language come with its own task |
| r | inverse_rotation_u_f32 | the forms of this language come with its own task |
| r | is_automorphism_f32 | the forms of this language come with its own task |
| r | is_derivation_f32 | the forms of this language come with its own task |
| r | is_zero_divisor_pair_f32 | the forms of this language come with its own task |
| r | is_zero_divisor_pair_i64 | the forms of this language come with its own task |
| r | is_zero_divisor_pair_ratio | the forms of this language come with its own task |
| r | left_mul_matrix_f32 | the forms of this language come with its own task |
| r | ln_f32 | the forms of this language come with its own task |
| r | mul_f32 | the forms of this language come with its own task |
| r | norm_large_i64 | the forms of this language come with its own task |
| r | norm_large_ratio | the forms of this language come with its own task |
| r | powf_f32 | the forms of this language come with its own task |
| r | quaternion_mul_f32 | the forms of this language come with its own task |
| r | right_mul_matrix_f32 | the forms of this language come with its own task |
| r | rotate_f32 | the forms of this language come with its own task |
| r | rotation_from_matrix_f32 | the forms of this language come with its own task |
| r | rotation_to_matrix_f32 | the forms of this language come with its own task |
| r | sin_f32 | the forms of this language come with its own task |
| r | sinh_f32 | the forms of this language come with its own task |
| r | slerp_f32 | the forms of this language come with its own task |
| r | slerp_i64 | the forms of this language come with its own task |
| r | slerp_ratio | the forms of this language come with its own task |
| r | split_cos_f32 | the forms of this language come with its own task |
| r | split_from_polar_f32 | the forms of this language come with its own task |
| r | split_from_polar_i64 | the forms of this language come with its own task |
| r | split_from_polar_ratio | the forms of this language come with its own task |
| r | split_octonion_mul_f32 | the forms of this language come with its own task |
| r | split_polar_f32 | the forms of this language come with its own task |
| r | split_quaternion_from_matrix_f32 | the forms of this language come with its own task |
| r | split_quaternion_kind_f32 | the forms of this language come with its own task |
| r | split_quaternion_to_matrix_f32 | the forms of this language come with its own task |
| r | split_sin_f32 | the forms of this language come with its own task |
| r | split_sqrt_f32 | the forms of this language come with its own task |
| r | to_euler_f32 | the forms of this language come with its own task |
| r | to_null_basis_f32 | the forms of this language come with its own task |
| r | to_rotation_vector_f32 | the forms of this language come with its own task |
| r | triality_identity_holds_f32 | the forms of this language come with its own task |
| r | triality_matrices_f32 | the forms of this language come with its own task |
| r | zero_divisor_from_octonions_f32 | the forms of this language come with its own task |
| wasm | angle_between_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | automorphism_from_triple_float_i64 | Integer real inputs use the Ratio form with bigint values and the same rounded output. |
| wasm | cd_norm_i64 | Integer real inputs use the Ratio form with bigint values and the same rounded output. |
| wasm | compose_u_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | dual_powf_i64 | Integer real inputs use the Ratio form with bigint values and the same rounded output. |
| wasm | from_axis_angle_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | from_axis_angle_i64 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | from_axis_angle_ratio | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | inverse_rotation_u_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | is_zero_divisor_pair_i64 | Integer real inputs use the Ratio form with bigint values and the same rounded output. |
| wasm | mul_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | norm_large_i64 | Integer real inputs use the Ratio form with bigint values and the same rounded output. |
| wasm | quaternion_mul_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | rotate_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | rotation_to_matrix_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | slerp_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | slerp_i64 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | slerp_ratio | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
| wasm | split_from_polar_i64 | Integer real inputs use the Ratio form with bigint values and the same rounded output. |
| wasm | split_octonion_mul_f32 | The plain function has no member in the JavaScript numeric wire tables; see wasm/js/README.md Number types. |
