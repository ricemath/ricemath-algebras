Attempt: fix the pyright finding in tools/check_wheels_workflow.py line 132.
Why: `download < version < upload` compared int | None values; pyright cannot narrow through the `found` bool.
Plan: return early when any step index is None, then compare; run pyright, the self-test and tools/gate.sh.
- Edited check_publish_steps to return early on None; next: run pyright and the self-test.
