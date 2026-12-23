This attempt addresses the reported rotation generator type and lint findings.
Read the repository scope and provenance rules before changing the generator.
Preserve generated reference values and verify the manifest after any source change.
Run focused rotation tests and the declared project gate before handing back the work.
The reported type errors are fixed using the existing oracle convention for dynamic mpmath values; unused work and list loops are removed, and precision is scoped with workdps. Pyright, vulture, refurb and ruff lint pass; regenerated fixture bytes are unchanged. Checking formatter configuration and awaiting the focused covariance test before the full gate.
