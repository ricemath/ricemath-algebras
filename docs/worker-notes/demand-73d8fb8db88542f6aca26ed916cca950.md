# Worker notes: ALGEBRAS-PYTHON-WHEEL-PYRMALGEBRAS (post-check fix run)

Fix the bloat finding (11 new files, budget 6) and the refurb report error.
Plan: drop the committed build artifact `python/pyrmalgebras.egg-info/` (4 files) and send egg_info to
`target/python-build`; drop `python/README.md` and inline the readme in pyproject.toml. New files left:
pyproject.toml, setup.py, py.typed, LICENSE-MIT, LICENSE-APACHE, wheels.yml = 6.
- refurb cannot be run in this session (needs approval); the egg-info removal may also clear its ValueError.
- removed noqa from setup.py (lint rule); cargo now via setuptools spawn + --manifest-path; rerunning gate
