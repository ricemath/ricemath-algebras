Continue the retained uncertainty implementation and resolve its review findings.
Read repository rules and inspect the allocation regression and bibliography registration.
Preserve the existing mathematical implementation unless focused checks find a defect.
Run only focused checks; the factory owns the full gate run.
Reproduced the bibliography failure; allocation code is already repaired. Added register entries for all 14 new forms using their existing derivations.
Registration exposed macro-generated forms hidden from the public-function scanner. Expanded the 13 forms into explicit functions with identical bodies and examples so all existing checks can inspect them.
Bibliography registration and its 14 checker tests pass; specs and language coverage pass. Correcting mw-test invocation to use its built-in cargo flags before rerunning focused Rust tests.
All static checks pass so far, including lint baseline and format. mw-test misinterprets Rust target arguments; using the equivalent focused offline cargo command to obtain actual test evidence.
Focused Rust suite passed: 79 tests including no-allocation, uncertainty values/slopes, marks and user docs. Workspace clippy passed. Added a function index table and corrected the conjugation method description.
All 18 uncertainty doctests pass. Added a combined-input analytic Jacobian check for all 13 dual forms, including the second derivative contribution and exact-input behavior.
Combined-input analytic test passes for all 13 dual forms. Marks, no-allocation, doctests, language coverage, number-form generation, bibliography, fixture integrity and lint checks pass; final optional-feature lint check is running.
Complete: retained bibliography failure repaired; allocation regression passes. Final default/no_std uncertainty tests, 18 doctests, workspace and exact-feature clippy, formatting and focused generator checks pass. Full gate deliberately deferred to the factory as required.
