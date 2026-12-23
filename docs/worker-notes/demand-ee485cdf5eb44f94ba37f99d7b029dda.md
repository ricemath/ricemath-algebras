I will reproduce the retained gate failure and identify its cause in the existing implementation.
I will preserve the expression acceptance criteria and keep changes within the packet scope.
I will run focused checks and the declared project gate, then record their results.
Reproduced all three retained failures: the package check rejects the generated expression table required by tests/expression.rs. Added that exact path to the gate package allowlist; existing negative package tests still enforce exclusions.
