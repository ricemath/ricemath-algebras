# Worker notes: ALGEBRAS-PYPI-PUBLISH-JOB-PYRMALGEBRAS

Plan: change .github/workflows/wheels.yml (py-v* trigger, new pins, publish job with trusted
publishing and a version check), add docs/python-release.md, and add a text check
tools/check_wheels_workflow.py (with --self-test) that tools/gate.sh runs.
Why: the workflow cannot run in the factory, so the gate checks its structure offline.

- Read wheels.yml and gate.sh; the gate already checks 40-hex pins for every workflow.
