I will resolve the retained package-test failure in the independent-check tests.
I will read the repository plan and verification reports, then preserve the existing findings and repairs.
I will use focused Rust and packaging checks; the factory will run the full gate.
The verifier embeds an excluded follow-up document; its new generator test also starts Python without a package guard. I will preserve both as repository-only tests in the existing excluded repository-links target.
Moved both repository-dependent checks unchanged into tests/sverif/repository.rs, loaded by the existing package-excluded repository_links target. The first package reproduction hit nested-workspace detection; isolation of the temporary package manifest will reproduce the real compile failure.
The pre-repair archive now reproduces the exact missing-followups compile error. Formatting passes. The mw-test wrapper rejected multiple target arguments and collected zero tests for file paths; I am trying a single Rust target name and preparing the repaired archive replay.
The repository targets pass (37 verifier tests and 5 repository tests), and the unpacked repaired archive passes all 37 verifier tests with only Rust/linker tools on PATH. Lint baseline and parts checks pass; exact-feature and no-default-feature replays are next.
