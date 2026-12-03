Fix the Python post-check findings without changing the binding API.
Read the project rules and inspect the affected Python symbols first.
Keep changes within the named Python files; run focused checks and the project gate.
Reproduced all Pyright findings; the current CodeGraph index has no symbols, so source reads are required.
Focused Python replay passes: 1,944 tests. Added metadata and ABI checks to prove the reported dynamic attributes are used.
Pyright now reports zero errors and warnings; Vulture and Refurb pass. Export names remain generated from the function table.
