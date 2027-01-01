I will inspect the retained uncertainty implementation and its review findings.
I will repair source, bibliography, and user text within the authorized scope.
I will run focused checks, including allocation and uncertainty tests; the full gate is reserved for the factory.
Inspection found the allocation and bibliography fixes already retained; the user-text check reproduced the changelog failure, which I corrected in its source part.
The regenerated changelog passes check_user_text; number-form and bibliography checks also pass. Focused allocation, uncertainty, README, documentation, and verification tests are running through mw-test.
Parts, bibliography, number-form, spec, formatting and lint-policy checks pass. Initial mw-test file arguments collected zero tests; I corrected the invocation to pass explicit Cargo test targets and started focused Clippy checks.
