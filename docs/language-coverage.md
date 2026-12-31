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
| excel | angle_between | the add-in calls only the wasm module and the module exports no angle function; a quaternion pair needs the module export first |
| excel | big_ratio_normalize | the result is a big-integer ratio record (numerator and denominator of unbounded size) that a cell cannot hold, and the wasm module exports no big ratio type |
| excel | big_ratio_quotient | the result is a big-integer ratio record (numerator and denominator of unbounded size) that a cell cannot hold, and the wasm module exports no big ratio type |
| excel | bracketing_length | the wasm module exports no length function for bracketings; the add-in calls only the wasm module |
| excel | from_axis_angle | the wasm module exports no axis-angle constructor; the add-in calls only the wasm module |
| excel | interval_inverse | the wasm module exports no scalar interval type; the add-in has interval work only through the evaluate_interval step list |
| excel | interval_mul | the wasm module exports no scalar interval type; the add-in has interval work only through the evaluate_interval step list |
| excel | interval_norm | the wasm module exports no scalar interval type; the add-in has interval work only through the evaluate_interval step list |
| excel | quaternion_mul | the wasm module exports no fixed quaternion product; the add-in has the product as the function mul with a quaternion signature |
| excel | ratio_inverse | the result is an exact ratio record of two integers that a cell cannot hold, and the wasm module exports no ratio type |
| excel | ratio_new | the result is an exact ratio record of two integers that a cell cannot hold, and the wasm module exports no ratio type |
| excel | rotate | the wasm module exports no vector rotation; the add-in calls only the wasm module |
| excel | rotate_u | the wasm module exports no uncertain vector rotation; the add-in calls only the wasm module |
| excel | rotation_to_matrix | the wasm module exports no rotation-to-matrix function; the add-in calls only the wasm module |
| excel | slerp | the wasm module exports no interpolation function; the add-in calls only the wasm module |
| excel | split_octonion_mul | the wasm module exports no split-octonion product; the add-in has the product as the function mul with a split-octonion signature |
| excel | table_product | the result is a whole multiplication table that exceeds one cell array of the add-in, and the wasm module exports no table function |
