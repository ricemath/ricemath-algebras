Documentation task: add Usage, Errors, Examples and See also to the 16 functions in cd, dual and exp_log.
Read repository rules, source and specs to keep ranges and errors grounded in this crate.
Keep all signatures, behavior, fixtures and tests unchanged; verify doctests, rustdoc links and the project gate.
- 2026-12-01T17:59:44Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-b3ec3b23164d414cbdbab4de1a4c602c.md.
Read all three specs and implementations; added the four requested sections and root-import examples to all 16 functions. Next verify documentation-only diff and run doctests.
Initial doctest run caught an edit-script match in module signature examples; corrected the script to match actual function declarations and regenerated the rustdoc edits.
All 39 doctests pass. Automated comparison against the original revision confirms rustdoc-only module changes; all 16 functions have ordered sections, root imports and Usage within eight lines. Full gate running.
Full standard test suite and validation-report comparison passed; the gate is now checking no_std tests and rustdoc warnings.
Complete: tools/gate.sh exited successfully with GATE GREEN; std and no_std suites, all 39 doctests, rustdoc with warnings as errors, fixture checks, validation report and microcontroller build passed. Only the requested module rustdoc and this required notes file differ from the original revision.
