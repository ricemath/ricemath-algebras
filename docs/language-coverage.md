# Language coverage

Each language package should have the same functions as the C header. When a function is not in a
language, it is in tools/language_gaps/LANGUAGE.txt until someone writes it.
Each file starts with a comment and lists function names in sorted order. A language with no gaps
has no file; the folder has no `.d` suffix and is not joined by tools/parts.py. A function that a
language cannot have, or has with another name, is in the table below with the reason.
The Excel Office.js add-in delegates arithmetic to the wasm wrapper. Its export exclusions below
describe that boundary; they do not imply that a worksheet cannot display a vector or a matrix.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
| --- | --- | --- |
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
