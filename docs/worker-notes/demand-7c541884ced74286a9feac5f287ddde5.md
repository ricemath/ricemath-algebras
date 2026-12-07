# Worker notes demand-7c541884ced74286a9feac5f287ddde5

Task ALGEBRAS-PYTHON-PYO3-PYRMALGEBRAS-1: new Cargo package python/pyo3 (pyo3 abi3, cdylib,
module pyrmalgebras._native_pyo3) with the exception classes of python/pyrmalgebras/_errors.py,
workspace exclude in root Cargo.toml, plain pytest tests in python/tests (project has no pytest-bdd).
Plan: check pyo3 is in the offline cargo registry, read _errors.py and _native.py, write package,
tests, run the gate.
