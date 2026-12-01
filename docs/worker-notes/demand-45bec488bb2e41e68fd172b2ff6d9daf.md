Implement multiplication matrices and octonion cross product within the assigned module.
Start with exact fixture replay tests and confirm missing-function failure.
Add checked, allocation-free implementations and algebraic property tests.
Run focused std/no_std tests and the declared project gate; preserve seed files.
Replay and property tests written first; focused build fails on all three missing matrix functions, as required.
CodeGraph reports an empty index; used named seed files directly without creating or changing the index.
Implemented checked sign-entry matrices and stack octonion cross product. Route P passes.
Exact left replay exposes fixture conflict: dual_min and split_complex_min expect NoValue although no entry negates MIN; preserve fixtures and report findings.
