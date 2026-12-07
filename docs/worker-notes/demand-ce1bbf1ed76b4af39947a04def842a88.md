# Worker notes: ALGEBRAS-PYPI-PUBLISH-JOB-PYRMALGEBRAS

Plan: change .github/workflows/wheels.yml (py-v* trigger, new pins, publish job with trusted
publishing and a version check), add docs/python-release.md, and add a text check
tools/check_wheels_workflow.py (with --self-test) that tools/gate.sh runs.
Why: the workflow cannot run in the factory, so the gate checks its structure offline.

- Read wheels.yml and gate.sh; the gate already checks 40-hex pins for every workflow.
- Changed wheels.yml (trigger, pins, publish job) and wrote docs/python-release.md.
- Wrote tools/check_wheels_workflow.py; first version failed the strict ruff baseline
  (annotations, f-strings, complexity); rewrote it. Check and 15-mutation self-test pass.
- Added the check to tools/gate.sh after the pin step; running the full gate now.
- Not changed: docs/python.md line 29 still says the workflow "publishes nothing" (out of scope).
- 2026-12-07T22:34:42Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-ce1bbf1ed76b4af39947a04def842a88.md, tools/check_wheels_workflow.py, tools/gate.sh.
- 2026-12-07T22:35:42Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-ce1bbf1ed76b4af39947a04def842a88.md, tools/check_wheels_workflow.py, tools/gate.sh.
- 2026-12-07T22:36:42Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-ce1bbf1ed76b4af39947a04def842a88.md, tools/check_wheels_workflow.py, tools/gate.sh.
- 2026-12-07T22:37:43Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-ce1bbf1ed76b4af39947a04def842a88.md, tools/check_wheels_workflow.py, tools/gate.sh.
- Full gate run: GATE GREEN (new step: check passes, 15 mutations rejected). Done.
