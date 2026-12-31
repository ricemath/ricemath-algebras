# Language coverage

Each language package should have the same functions as the C header. When a function is not in a
language, it is in tools/language_gaps/LANGUAGE.txt until someone writes it.
Each file starts with a comment and lists function names in sorted order. A language with no gaps
has no file; the folder has no `.d` suffix and is not joined by tools/parts.py. A function that a
language cannot have, or has with another name, is in the table below with the reason. The table is
empty now: all missing functions are in the list.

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
