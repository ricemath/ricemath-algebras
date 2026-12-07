KEY_TAIL: SVERIF-FIX-R2-1-BINDING-POINTER-PROBES
TITLE: Probe every export pointer in the C binding
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 statement D5.4 (no ignored test; none to turn on). Files it may change: capi/tests/replay.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every exported C function, when each pointer argument is NULL in turn, then the documented error kind is returned and outputs are unchanged (capi/tests/replay.rs).
2. Given the probe, when the report is read, then D5.4 is marked yes with the test name.

KEY_TAIL: SVERIF-FIX-R2-2-COMMENT-CITATION-AUDIT
TITLE: Compare comments and citation locators with specs
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 statements D6.4 and D6.7 (no ignored test). Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item doc comment, when compared with its spec, then error, range and provenance statements agree (tests/sverif.rs).
2. Given each citation locator in docs, when compared with the spec read field, then none names an unread locator (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R2-3-GATE-WINE-RUNTIME
TITLE: Record a full gate run with a writable Wine directory
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 statement D7.8 (no ignored test). Files it may change: docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a runtime with a writable Wine server directory, when tools/gate.sh runs, then it exits 0 with GATE GREEN and the report records D7.8 as yes.
