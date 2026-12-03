Fix the Python post-check findings without changing the binding API.
Read the project rules and inspect the affected Python symbols first.
Keep changes within the named Python files; run focused checks and the project gate.
Reproduced all Pyright findings; the current CodeGraph index has no symbols, so source reads are required.
Focused Python replay passes: 1,944 tests. Added metadata and ABI checks to prove the reported dynamic attributes are used.
Pyright now reports zero errors and warnings; Vulture and Refurb pass. Export names remain generated from the function table.
Started the full gate after clean focused static checks; checking the final line budget while it runs.
The full gate reached Go staticcheck but its default cache is outside the writable sandbox. Retry with XDG_CACHE_HOME inside target/.
The gate passes Go checks after redirecting only the cache; Python remains within the requested code budget using standard-library assertions.
Complete: Pyright reports zero errors and warnings; Ruff check/format, Vulture and Refurb pass; the full gate ends GATE GREEN with 1,944 Python tests passing in 1.84 seconds. No git write was run.
