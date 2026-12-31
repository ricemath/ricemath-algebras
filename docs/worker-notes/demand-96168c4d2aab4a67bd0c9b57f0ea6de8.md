I will inspect the Go API and its replay tests for the 26 requested C-header names.
I will document existing equivalents and implement only functions that are missing.
I will regenerate the Go gap list and run focused Go and language parity checks.
The full project gate is reserved for factory validation under the session rules.
Inspection found existing Go equivalents for most names; interval inverse and bracketing length need public entry points. Next I will add failing tests and map the existing names without duplicating their APIs.
The new tests first failed on undefined public names, then passed after adding IntervalInverse and BracketingLength with overflow validation. The gap checker now passes and has removed all 26 requested Go names; I am adding replay evidence and documentation before running all Go checks.
