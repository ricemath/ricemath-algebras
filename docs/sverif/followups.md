KEY_TAIL: SVERIF-FIX-R3-1-UPSTREAM-SCOPE-LISTING
TITLE: Check the Schafer and Baez scope listing for D1.11
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 statement D1.11, Schafer/Baez part (no ignored test; none to turn on). The sympy part is already yes. The owner must supply the Schafer and Baez texts, or an authorized listing of their constructions, in a repository folder. Do not download an external source. Files it may change: docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the supplied Schafer and Baez texts, when each named construction, property and identity is compared with the in-scope set and the PLAN.md later list, then the report names every upstream item that is in neither set, or states that there is none, with a read locator for each item (docs/sverif/report.md).
2. Given the comparison, when docs/sverif/report.md is read, then D1.11 is marked yes with the locators, and F1 is closed.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is `GATE GREEN`.
