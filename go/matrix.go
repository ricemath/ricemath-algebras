package algebras

// LeftMulMatrix writes row-major L_a with a*x=L_a*x, retaining the units of a.
// InvalidInputError checks a then out; a required overflowing negation gives NoValueError.
func LeftMulMatrix[T int64 | float32 | float64](sig *Signature, a, out []T) error {
	return multiplicationMatrix(sig, a, out, true)
}

// RightMulMatrix writes row-major R_a with x*a=R_a*x, retaining the units of a.
// InvalidInputError checks a then out; a required overflowing negation gives NoValueError.
func RightMulMatrix[T int64 | float32 | float64](sig *Signature, a, out []T) error {
	return multiplicationMatrix(sig, a, out, false)
}

func multiplicationMatrix[T int64 | float32 | float64](sig *Signature, a, out []T, left bool) error {
	if e := checkElement(sig, "a", a); e != nil {
		return e
	}
	n := sig.Dim()
	if e := checkOut(out, n*n); e != nil {
		return e
	}
	for k := 0; k < n; k++ {
		for j := 0; j < n; j++ {
			i := k ^ j
			var s int8
			if left {
				s = sign(sig, i, j)
			} else {
				s = sign(sig, j, i)
			}
			value, e := (Arithmetic[T]{}).CheckedMul(a[i], T(s))
			if e != nil {
				return e
			}
			out[k*n+j] = value
		}
	}
	return nil
}

// Cross7 returns Im((0,u)*(0,v)) in the standard octonions, in input-product units.
// InvalidInputError checks u then v; overflow in the full octonion product gives NoValueError.
func Cross7[T int64 | float32 | float64](u, v [7]T) ([7]T, error) {
	f := Arithmetic[T]{}
	for i, a := range [2][7]T{u, v} {
		for _, x := range a {
			if !f.IsValid(x) {
				return [7]T{}, &InvalidInputError{Name: []string{"u", "v"}[i], Reason: "a coefficient is NaN or infinite"}
			}
		}
	}
	var a, b, product [8]T
	copy(a[1:], u[:])
	copy(b[1:], v[:])
	sig := Signature{gammas: []int8{-1, -1, -1}}
	if e := Mul(&sig, a[:], b[:], product[:]); e != nil {
		return [7]T{}, e
	}
	return [7]T(product[1:]), nil
}

func twoTermZero(sig *Signature, i, j, k, l int, s, t int8) bool {
	indices := [4]int{i ^ k, i ^ l, j ^ k, j ^ l}
	values := [4]int8{sign(sig, i, k), t * sign(sig, i, l), s * sign(sig, j, k), s * t * sign(sig, j, l)}
	for _, index := range indices {
		var sum int8
		for p, other := range indices {
			if other == index {
				sum += values[p]
			}
		}
		if sum != 0 {
			return false
		}
	}
	return true
}

// TwoTermZeroDivisors enumerates (e_i+s*e_j)(e_k+t*e_l)=0 for i<j,k<l in i,j,s,k,l,t order.
// Indices/signs are dimensionless; signs iterate +1,-1. Returns the total, writes the available prefix,
// and preserves unused slots. No errors: all four basis terms and sums fit in int8.
func TwoTermZeroDivisors(sig *Signature, out [][6]int8) int {
	count, n := 0, sig.Dim()
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			for _, s := range [2]int8{1, -1} {
				for k := 0; k < n; k++ {
					for l := k + 1; l < n; l++ {
						for _, t := range [2]int8{1, -1} {
							if twoTermZero(sig, i, j, k, l, s, t) {
								if count < len(out) {
									out[count] = [6]int8{int8(i), int8(j), s, int8(k), int8(l), t}
								}
								count++
							}
						}
					}
				}
			}
		}
	}
	return count
}

// IsZeroDivisorPair tests a!=0,b!=0,a*b=0 exactly, also for floating coefficients.
// Coefficients have arbitrary consistent units. InvalidInputError checks a then b;
// overflow of the ordered product gives NoValueError.
func IsZeroDivisorPair[T int64 | float32 | float64](sig *Signature, a, b []T) (bool, error) {
	if e := checkElement(sig, "a", a); e != nil {
		return false, e
	}
	if e := checkElement(sig, "b", b); e != nil {
		return false, e
	}
	if allZero(a) || allZero(b) {
		return false, nil
	}
	var product [64]T
	if e := Mul(sig, a, b, product[:]); e != nil {
		return false, e
	}
	return allZero(product[:sig.Dim()]), nil
}

func allZero[T int64 | float32 | float64](a []T) bool {
	for _, x := range a {
		if x != 0 {
			return false
		}
	}
	return true
}
