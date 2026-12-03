Fix the reported Ruff import-order finding in the Python thread test.
Read repository rules and preserve the existing task scope.
Run Ruff, the Python tests, and the declared gate to verify the correction.
Reproduced I001 with default Ruff settings; expanded the import to pass both default and gate configurations. Python lint and format checks pass; running pytest and the full gate next.
