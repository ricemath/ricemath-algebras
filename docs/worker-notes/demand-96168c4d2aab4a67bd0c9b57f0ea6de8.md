I will inspect the Go API and its replay tests for the 26 requested C-header names.
I will document existing equivalents and implement only functions that are missing.
I will regenerate the Go gap list and run focused Go and language parity checks.
The full project gate is reserved for factory validation under the session rules.
Inspection found existing Go equivalents for most names; interval inverse and bracketing length need public entry points. Next I will add failing tests and map the existing names without duplicating their APIs.
The new tests first failed on undefined public names, then passed after adding IntervalInverse and BracketingLength with overflow validation. The gap checker now passes and has removed all 26 requested Go names; I am adding replay evidence and documentation before running all Go checks.
Added direct inverse replay from tests/data/plain_api.tsv and expanded header coverage to check the existing aliases and BigRatio method. Overflow now returns ErrNoValue consistently with checked arithmetic; invalid factor counts still return ErrInvalidInput.
Documentation, examples, and the inverse replay are written. Focused API and header tests pass; the complete Go tests, vet, staticcheck, golangci-lint, and mw-test are running, with the full factory gate intentionally deferred.
The Go suite caught missing input tables in the two new README sections; those are fixed. Vet and golangci-lint passed; staticcheck hit a read-only cache, so its retry will use a writable temporary cache.
The full Go suite now passes (9.022 s), including both README examples and all new tests. Staticcheck passes with a writable cache, vet passes, and golangci-lint reports 0 issues. An exact base comparison confirms 40 -> 14 Go gaps, with precisely the 26 requested removals and no additions; race and standalone-copy checks are next.
The standalone Go copy passes (5.822 s), build and formatting checks pass, and page/bibliography checks pass. mw-test selected zero Rust tests for the supplied selectors, so it provides no pass evidence; native Go commands provide the task validation. Race checking is still running.
