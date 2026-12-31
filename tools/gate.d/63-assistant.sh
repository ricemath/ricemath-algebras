# Assistant descriptions use the C library already built for the Python step.
step "Assistant catalogue: missing-entry self-test, examples and natural-language search"
(
    export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1
    export RICEMATH_ALGEBRAS_LIB="$PWD/target/release/libricemath_algebras_capi.so"
    python3 tools/check_assistant.py pyrmathalgebras --self-test
    python3 tools/check_assistant.py pyrmathalgebras
    node --test tests/assistant.mjs
)
step "Assistant catalogue: installed wheel resource, native functions and examples"
(
    unset PYTHONPATH RICEMATH_ALGEBRAS_LIB
    export PYTHONDONTWRITEBYTECODE=1
    export ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python"
    node --test tests/assistant.mjs
)
