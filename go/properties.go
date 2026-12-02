package algebras

func basisAssociator(sig *Signature, i, j, k int) int {
	return int(sign(sig, i, j))*int(sign(sig, i^j, k)) - int(sign(sig, j, k))*int(sign(sig, i, j^k))
}

// IsCommutative checks xy = yx exactly on the basis; unitless, no errors.
func IsCommutative(sig *Signature) bool {
	for i := range sig.Dim() {
		for j := range sig.Dim() {
			if sign(sig, i, j) != sign(sig, j, i) {
				return false
			}
		}
	}
	return true
}

// IsAssociative checks (xy)z = x(yz) on the basis; unitless, no errors.
func IsAssociative(sig *Signature) bool {
	for i := range sig.Dim() {
		for j := range sig.Dim() {
			for k := range sig.Dim() {
				if basisAssociator(sig, i, j, k) != 0 {
					return false
				}
			}
		}
	}
	return true
}

// IsAlternative checks (xx)y = x(xy) and y(xx) = (yx)x; unitless, no errors.
func IsAlternative(sig *Signature) bool {
	for i := range sig.Dim() {
		for j := range sig.Dim() {
			for k := range sig.Dim() {
				if basisAssociator(sig, i, j, k)+basisAssociator(sig, j, i, k) != 0 || basisAssociator(sig, k, i, j)+basisAssociator(sig, k, j, i) != 0 {
					return false
				}
			}
		}
	}
	return true
}

// IsFlexible checks (xy)x = x(yx) on the basis; unitless, no errors.
func IsFlexible(sig *Signature) bool {
	for i := range sig.Dim() {
		for j := range sig.Dim() {
			for k := range sig.Dim() {
				if basisAssociator(sig, i, j, k)+basisAssociator(sig, k, j, i) != 0 {
					return false
				}
			}
		}
	}
	return true
}

// IsComposition checks N(xy) = N(x)N(y), including degenerate norms;
// unitless, no errors.
func IsComposition(sig *Signature) bool {
	n := sig.Dim()
	for i := range n {
		for j := range n {
			s := int(sign(sig, i, j))
			if int(sig.weight(i^j))*s*s != int(sig.weight(i))*int(sig.weight(j)) {
				return false
			}
		}
	}
	for i := range n {
		for i2 := i + 1; i2 < n; i2++ {
			for j := range n {
				j2 := i ^ i2 ^ j
				if j < j2 && int(sig.weight(i^j))*int(sign(sig, i, j))*int(sign(sig, i2, j2))+int(sig.weight(i^j2))*int(sign(sig, i, j2))*int(sign(sig, i2, j)) != 0 {
					return false
				}
			}
		}
	}
	return true
}
