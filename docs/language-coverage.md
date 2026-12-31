# Language coverage

Each language package should have the same functions as the C header. When a function is not in a
language, it is in tools/language_gaps/LANGUAGE.txt until someone writes it.
Each file starts with a comment and lists function names in sorted order. A language with no gaps
has no file; the folder has no `.d` suffix and is not joined by tools/parts.py. A function that a
language cannot have, or has with another name, is in the table below with the reason. The table records established names and technical exceptions.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
| --- | --- | --- |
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
