I will add the twelve exp_log and matrix C exports in capi/src/lib.rs.
I will first read the plan, ABI helpers, and core signatures, then write failing unit tests.
The wrappers will delegate all mathematics to the core and preserve output and error-detail rules.
I will run focused C API tests and tools/gate.sh; the launcher handles commits.
Read the existing ABI and core methods; new output wrappers will stage results so errors preserve caller buffers. Tests will load generated fixture inputs rather than type fixture values.
The tests first failed on the twelve missing exports. All fourteen C API tests now pass; I am extending edge coverage and checking workspace lint before the gate.
