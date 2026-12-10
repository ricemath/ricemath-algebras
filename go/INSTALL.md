# Install algebras for Go

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The module is pure Go.

## Install

Get the newest version:

```sh
go get ricemath.com/algebras@latest
```

Get a fixed version:

```sh
go get ricemath.com/algebras@v0.1.1
```

Import the package:

```go
import "ricemath.com/algebras"
```

## Check

Make a file `main.go` with this program:

```go
package main

import (
	"fmt"

	"ricemath.com/algebras"
)

func main() {
	sign, index, _ := algebras.BasisProduct(new(algebras.Signature), 0, 0)
	fmt.Println(sign, index, algebras.Version)
}
```

Run it with `go run .`. It prints the sign, the index and the version.

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads this form from version 1.25.

## Offline builds

Copy the dependencies into your project, then build without the network:

```sh
go mod vendor
go build -mod=vendor ./...
```

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras/go
go test ./...
```

Some tests read the files of the repository. They run only in a clone.

## For maintainers

The repository has no cgo package in go/ today. If a cgo package is added in go/cgo, it builds only with the build tag `ricemath_capi`.
