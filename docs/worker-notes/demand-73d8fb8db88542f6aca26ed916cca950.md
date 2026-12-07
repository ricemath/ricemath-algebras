# Worker notes: ALGEBRAS-PYTHON-WHEEL-PYRMALGEBRAS
Plan: rename python/ricemath_algebras -> python/pyrmalgebras, update imports in python/, docs, README, gate.
_native.load(): env override, then _lib/ beside module, then target/release.
Add python/pyproject.toml + setup.py (build_py runs cargo, copies the C library; binary Distribution).
Add gate step "Python: wheel build, install and replay" and .github/workflows/wheels.yml (cibuildwheel, no publish).
Why: owner decision 2026-12-07, installed package must find its library.
- ruff clean; running full gate
