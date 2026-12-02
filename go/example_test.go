package algebras_test

import (
	"errors"
	"fmt"

	algebras "github.com/ricemath/ricemath-algebras-rust/go"
)

// ExampleBasisProduct uses exact.tsv, real_e0_e0.
func ExampleBasisProduct() {
	// docs:start
	sig := new(algebras.Signature) // The zero value is the real algebra.
	sign, index, err := algebras.BasisProduct(sig, 0, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("e0 * e0 = %d e%d\n", sign, index)
	// docs:end

	// Output:
	// e0 * e0 = 1 e0
}

// ExampleInverse uses values.tsv, real_r0.
func ExampleInverse() {
	sig := new(algebras.Signature)
	out := make([]float64, 1)
	err := algebras.Inverse(sig, []float64{-2.32207}, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Inverse: %.10g\n", out)
	// Output:
	// Inverse: [-0.4306502388]
}

// ExampleDualSin uses values.tsv, r0.
func ExampleDualSin() {
	out, err := algebras.DualSin([2]float64{1.41228, -2.97239})
	if err != nil {
		panic(err)
	}
	fmt.Printf("DualSin: %.10g\n", out)
	// Output:
	// DualSin: [0.9874625729 -0.4692015975]
}

// ExampleExp uses values.tsv, real_r0.
func ExampleExp() {
	sig := new(algebras.Signature)
	out := make([]float64, 1)
	err := algebras.Exp(sig, []float64{-1.55411}, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Exp: %.10g\n", out)
	// Output:
	// Exp: [0.2113774249]
}

// Example_errors uses exact.tsv, real_i_out.
func Example_errors() {
	// docs:start
	sig := new(algebras.Signature)
	_, _, err := algebras.BasisProduct(sig, 1, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, algebras.ErrInvalidInput))
	var invalid *algebras.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s\nreason: %s\n", invalid.Name, invalid.Reason)
	}
	// docs:end

	// Output:
	// invalid input: true
	// argument: i
	// reason: must be below the dimension of the signature
}
