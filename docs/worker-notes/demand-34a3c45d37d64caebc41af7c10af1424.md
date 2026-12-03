Fix the Python post-check findings without changing the binding API.
Read the project rules and inspect the affected Python symbols first.
Keep changes within the named Python files; run focused checks and the project gate.
Reproduced all Pyright findings; the current CodeGraph index has no symbols, so source reads are required.
