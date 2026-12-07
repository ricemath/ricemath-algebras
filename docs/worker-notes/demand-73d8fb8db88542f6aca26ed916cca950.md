# Worker notes: ALGEBRAS-PYTHON-WHEEL-PYRMALGEBRAS (post-check fix run)

Fix the bloat finding (11 new files, budget 6) and the refurb report error.
Plan: drop the committed build artifact `python/pyrmalgebras.egg-info/` (4 files) and send egg_info to
`target/python-build`; drop `python/README.md` and inline the readme in pyproject.toml. New files left:
pyproject.toml, setup.py, py.typed, LICENSE-MIT, LICENSE-APACHE, wheels.yml = 6.
- refurb cannot be run in this session (needs approval); the egg-info removal may also clear its ValueError.
- removed noqa from setup.py (lint rule); cargo now via setuptools spawn + --manifest-path; rerunning gate
- 2026-12-07T19:11:29Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-73d8fb8db88542f6aca26ed916cca950.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/examples/example.py, python/pyproject.toml, python/pyrmalgebras/__init__.py, python/pyrmalgebras/__init__.pyi, python/pyrmalgebras/_errors.py, python/pyrmalgebras/_functions.py.
- 2026-12-07T19:12:30Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-73d8fb8db88542f6aca26ed916cca950.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/examples/example.py, python/pyproject.toml, python/pyrmalgebras/__init__.py, python/pyrmalgebras/__init__.pyi, python/pyrmalgebras/_errors.py, python/pyrmalgebras/_functions.py.
- 2026-12-07T19:13:30Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-73d8fb8db88542f6aca26ed916cca950.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/examples/example.py, python/pyproject.toml, python/pyrmalgebras/__init__.py, python/pyrmalgebras/__init__.pyi, python/pyrmalgebras/_errors.py, python/pyrmalgebras/_functions.py.
