Repair attempt: reduce the dual Go port to the required 400-line budget.
Preserve public formulas, error checks, fixture replays, and property coverage.
Change only dual source/tests and this required worker note; run focused tests and project gate.
Inspected both dual files: 461 lines; preserve all tests by reusing scalarRequire and simplifying replay bookkeeping.
Replaced duplicate assertion blocks with scalarRequire; table-driven properties preserve all Rust property cases. Focused race tests underway.
Focused race tests passed. Retained every property and both 207-row inverse replays; finishing line-budget reduction and full gate.
Reduced dual files to 389 lines. Gate reached Go lint, then failed on a read-only staticcheck cache; rerun with writable /tmp caches.
Complete: 389 dual source/test lines; all Rust property ports retained, focused race checks passed, full gate ended GATE GREEN with writable caches.
