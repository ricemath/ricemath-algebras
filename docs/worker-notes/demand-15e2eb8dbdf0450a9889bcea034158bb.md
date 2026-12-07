# Worker notes: ALGEBRAS-PYTHON-PYO3-PYRMALGEBRAS-3

Plan: switch pyrmalgebras/__init__.py to prefer the pyo3 module (_native_pyo3) with ctypes fallback;
move python/pyproject.toml to maturin (bindings pyo3, module-name pyrmalgebras._native_pyo3, abi3) keeping
the C library in the wheel; rewrite wheels.yml with maturin-action (owner pins); gate wheel step builds with
maturin and checks the pyo3 import + replay; docs/python.md note on call overhead; plain pytest tests
in python/tests/test_pyo3_wheel.py (project has no pytest-bdd).

- start: read gate.sh, pyproject, setup.py, tests.
