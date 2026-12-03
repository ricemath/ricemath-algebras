Fix the reported Ruff import-order finding in the Python thread test.
Read repository rules and preserve the existing task scope.
Run Ruff, the Python tests, and the declared gate to verify the correction.
Reproduced I001 with default Ruff settings; expanded the import to pass both default and gate configurations. Python lint and format checks pass; running pytest and the full gate next.
All 3311 Python tests passed in 11.81 seconds; default import lint, project Ruff checks, and formatting pass. Full gate is progressing through existing checks; documentation examples passed.
Gate stopped at Go staticcheck because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME in writable /tmp; no source or gate changes needed.
