# Each language has each function of the C header, or a listed gap or reason.
step "Language functions: header against languages and library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_algebras_capi.so
