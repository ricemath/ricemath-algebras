Start: check header for 10 fns (brackets/intervals), add capi exports, then bindings. Commit often.
Plan: new capi/src/brackets.rs (steps as i32 codes: k>=0 Input, -1 Mul,-2 Add,-3 Sub,-4 Neg,-5 Conj,-6 Inv), header decl in exact.h, C test, then languages.
C done+tested (capi/src/brackets.rs, exact.h, capi/tests/brackets.rs), clippy clean. Next: python, then others, docs.
python done+tested (test_brackets.py). Next: docs c-api-exact/functions/python, CHANGELOG; remaining langs open -> PARTIAL
docs done for C, python, changelog. Next: one more language (R/fortran?) if turns allow.
R done+tested. Remaining: csharp java perl matlab fortran cobol excel-xll -> PARTIAL
