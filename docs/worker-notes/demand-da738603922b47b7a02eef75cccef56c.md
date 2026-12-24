Fixed gocritic sloppyReassign in go/exact.go InverseExact: used a scoped `conjErr` instead of reassigning `err`.
go test ./... passes. No #[expect] or baseline.txt entry exists for go/exact.go, so no baseline change.
