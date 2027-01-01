I will resolve the retained package-test failure in the independent-check tests.
I will read the repository plan and verification reports, then preserve the existing findings and repairs.
I will use focused Rust and packaging checks; the factory will run the full gate.
The verifier embeds an excluded follow-up document; its new generator test also starts Python without a package guard. I will preserve both as repository-only tests in the existing excluded repository-links target.
Moved both repository-dependent checks unchanged into tests/sverif/repository.rs, loaded by the existing package-excluded repository_links target. The first package reproduction hit nested-workspace detection; isolation of the temporary package manifest will reproduce the real compile failure.
