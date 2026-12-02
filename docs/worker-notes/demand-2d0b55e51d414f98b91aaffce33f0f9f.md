This attempt addresses the 516-line bloat finding for the Go division port.
I will preserve the eight exported functions and fixture coverage while reducing duplicated code.
Only the two Go division files will change, apart from this required worker note.
I will run focused Go tests and the project gate after editing.
The existing port has 516 lines; its repeated checked product sequences are the main reduction opportunity.
CodeGraph reports the current checkout but has no indexed symbols, so repository source reads use the shell fallback.
The shared product evaluator removes 80 implementation lines and passes the focused race tests with unchanged fixture results.
I am consolidating duplicate validation checks and replay dispatch without omitting property tests.
Focused race tests still pass after consolidating validation; golangci-lint reports zero issues.
All fixture and property tests remain; shorter API comments retain formulas, units and errors.
The gate passed the Rust checks but stopped because staticcheck cannot write its default cache; the retry uses a temporary cache directory.
Further test consolidation retains all assertions and brings the two Go files below 400 lines.
Final verification: all fixture and property assertions pass, the focused race tests pass, and the final project gate exits 0 with GATE GREEN; the full patch is 398 added lines including this note.
