# Language coverage

Each language package should have the same functions as the C header. When a function is not in a
language, it is in tools/language_gaps/LANGUAGE.txt until someone writes it.
Each file starts with a comment and lists function names in sorted order. A language with no gaps
has no file; the folder has no `.d` suffix and is not joined by tools/parts.py. A function that a
language cannot have, or has with another name, is in the table below with the reason. The table records established names and technical exceptions.
The Excel Office.js add-in delegates arithmetic to the wasm wrapper. Its export exclusions below
describe that boundary; they do not imply that a worksheet cannot display a vector or a matrix.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
| --- | --- | --- |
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
| excel | big_ratio_normalize | the wasm wrapper exports no big ratio type; its numeric wire and the add-in's number ranges cannot preserve arbitrary-size integers exactly |
| excel | big_ratio_quotient | the wasm wrapper exports no big ratio type; its numeric wire and the add-in's number ranges cannot preserve arbitrary-size integers exactly |
| excel | bracketing_length | the wasm module exports no length function for bracketings; the add-in calls only the wasm module |
| excel | from_axis_angle | the wasm module exports no axis-angle constructor; the add-in calls only the wasm module |
| excel | interval_inverse | the wasm wrapper exports no direct interval inverse; its bracket group accepts paired bounds for expression evaluation, not interval division |
| excel | interval_mul | the wasm wrapper exports no direct interval product; the add-in evaluates interval products through evaluate_interval and its expression steps |
| excel | interval_norm | the wasm wrapper exports no direct interval norm; its bracket group accepts paired bounds for expression evaluation, not a norm operation |
| excel | quaternion_mul | the name is ALGEBRAS.MUL with signature {-1,-1}; the TypeScript export is mul |
| excel | ratio_inverse | the wasm wrapper exports no scalar ratio type; the add-in's f64 number ranges cannot preserve every 128-bit numerator and denominator exactly |
| excel | ratio_new | the wasm wrapper exports no scalar ratio type; the add-in's f64 number ranges cannot preserve every 128-bit numerator and denominator exactly |
| excel | rotate | the wasm module exports no vector rotation; the add-in calls only the wasm module |
| excel | rotate_u | the wasm module exports no uncertain vector rotation; the add-in calls only the wasm module |
| excel | rotation_to_matrix | the wasm module exports no rotation-to-matrix function; the add-in calls only the wasm module |
| excel | slerp | the wasm module exports no interpolation function; the add-in calls only the wasm module |
| excel | split_octonion_mul | the name is ALGEBRAS.MUL with signature {-1,-1,1}; the TypeScript export is mul |
| excel | table_product | the wasm wrapper exports no octonion table-product function; the add-in calls only the wasm wrapper |
| go | associator_interval | the name is IntervalAssociator |
| go | big_ratio_normalize | the name is NewBigRatio |
| go | big_ratio_quotient | the name is BigRatio.ExactDiv |
| go | cd_conj | the name is Conj |
| go | cd_mul | the name is Mul |
| go | cd_norm | the name is Norm |
| go | conj_interval | the name is IntervalConj |
| go | div_rem_left | the name is HurwitzDivRemLeft and OctonionDivRemLeft |
| go | div_rem_right | the name is HurwitzDivRemRight and OctonionDivRemRight |
| go | division_associator | the name is Associator |
| go | division_commutator | the name is Commutator |
| go | division_div_left | the name is DivLeft |
| go | division_div_right | the name is DivRight |
| go | division_inverse | the name is Inverse |
| go | division_moufang_left | the name is MoufangLeft |
| go | division_moufang_middle | the name is MoufangMiddle |
| go | division_moufang_right | the name is MoufangRight |
| go | evaluate_interval | the name is IntervalEvaluate |
| go | for_each | the name is HurwitzForEach and OctonionForEach |
| go | nearest_exact | the name is HurwitzNearestExact and OctonionNearestExact |
| go | product_all_orders_interval | the name is IntervalProductAllOrders |
| go | ratio_inverse | the name is FractionInverse |
| go | ratio_new | the name is NewRatio |
| go | table_product | the name is OctonionTableProduct |
| perl | big_ratio_normalize | the name is Math::RiceMath::Algebras::big_ratio |
| perl | cd_conj | the name is Math::RiceMath::Algebras::conj |
| perl | cd_mul | the name is Math::RiceMath::Algebras::mul |
| perl | cd_norm | the name is Math::RiceMath::Algebras::norm |
| perl | check_expression | the name is Math::RiceMath::Algebras::Expression::expression_check |
| perl | division_associator | the name is Math::RiceMath::Algebras::associator |
| perl | division_commutator | the name is Math::RiceMath::Algebras::commutator |
| perl | division_div_left | the name is Math::RiceMath::Algebras::div_left |
| perl | division_div_right | the name is Math::RiceMath::Algebras::div_right |
| perl | division_inverse | the name is Math::RiceMath::Algebras::inverse |
| perl | division_moufang_left | the name is Math::RiceMath::Algebras::moufang_left |
| perl | division_moufang_middle | the name is Math::RiceMath::Algebras::moufang_middle |
| perl | division_moufang_right | the name is Math::RiceMath::Algebras::moufang_right |
| perl | interval_inverse | the name is Math::RiceMath::Algebras::Interval::inverse_interval |
| perl | interval_mul | the name is Math::RiceMath::Algebras::Interval::mul_interval |
| perl | interval_norm | the name is Math::RiceMath::Algebras::Interval::norm_interval |
| perl | ratio_new | the name is Math::RiceMath::Algebras::ratio |
