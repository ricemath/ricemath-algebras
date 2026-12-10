# Contributing to algebras (Go)

## Where behaviour comes from

The Go code is a port. The behaviour comes from the Rust crate and from the `spec/` folder of the repository. A change starts there. Then change the Go code to match.

## Test

In the `go/` folder:

```sh
go test ./...
```

For all checks of the repository, run `tools/gate.sh` in the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs these tools: `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in `.golangci.yml`. The module keeps the standard library only: no `require` line in `go.mod` and no `go.sum` file.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. Do not edit them. The gate checks that they are equal.

## Problems

Report problems at https://github.com/ricemath/ricemath-algebras/issues.
