Implement multiplication matrices and octonion cross product within the assigned module.
Start with exact fixture replay tests and confirm missing-function failure.
Add checked, allocation-free implementations and algebraic property tests.
Run focused std/no_std tests and the declared project gate; preserve seed files.
Replay and property tests written first; focused build fails on all three missing matrix functions, as required.
CodeGraph reports an empty index; used named seed files directly without creating or changing the index.
Implemented checked sign-entry matrices and stack octonion cross product. Route P passes.
Exact left replay exposes fixture conflict: dual_min and split_complex_min expect NoValue although no entry negates MIN; preserve fixtures and report findings.
Clippy passes; right matrix exact replay 24/12 and cross7 exact replay 11/1 pass. All route P checks pass.
Fixture issue: left_mul_matrix dual_min, sig=1:0, args=0;-9223372036854775808; found Ok([0,0,-9223372036854775808,0]); expected NoValue, no numeric bound.
Fixture issue: left_mul_matrix split_complex_min, sig=1:1, args=0;-9223372036854775808; found Ok([0,-9223372036854775808,-9223372036854775808,0]); expected NoValue, no numeric bound.
Method: L[k][j]=sign(sig,k xor j,j)*a[k xor j] with checked multiplication. Neither failing case requires negation; added explicit MIN regression coverage.
