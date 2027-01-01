# Language coverage

Each language package should have the same functions as the C header. When a function is not in a
language, it is in tools/language_gaps/LANGUAGE.txt until someone writes it.
Each file starts with a comment and lists function names in sorted order. A language with no gaps
has no file; the folder has no `.d` suffix and is not joined by tools/parts.py. A function that a
language cannot have, or has with another name, is in the table below with the reason. The table records existing names and technical exceptions.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
| --- | --- | --- |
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
