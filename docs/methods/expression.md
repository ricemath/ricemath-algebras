# Methods of the expression functions of src/expression.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## check_expression

**What it calculates:** the stack size (in elements) that `evaluate` needs for a postfix expression.

**Steps the code does:** walks the steps with a counter of the stack height; `Input(k)` needs `k < input_count`; a step that pops needs that many elements on the stack; at the end the height must be exactly 1; the answer is the largest height seen.

**Range and errors:** Errors: `ExpressionError` with the step position (too few elements, input out of range, or position `steps.len()` for a final height other than 1).

**Source:** none read; stack-height counting is written here from the postfix rule of the module doc.

## evaluate

**What it calculates:** the value of a postfix expression on given inputs.

**Steps the code does:** checks the expression and the buffers; for each step pushes an input or pops one or two elements and pushes the result of the product, sum, difference, negative, conjugate or inverse of the coefficient type; copies the one element left to `out`.

**Range and errors:** Errors: InvalidInput for a bad expression, a short stack or output, a missing or invalid input; NoValue when a step has no value or does not fit.

**Source:** none read; the postfix evaluation is written here from the postfix rule of the module doc. The product, inverse and norm steps use the functions of `cd` and `division`.

## left_bracketing

**What it calculates:** the word `((x0 x1) x2) ...` of `n` factors.

**Steps the code does:** writes `Input(0)`, `Input(1)`, `Mul`, then for each further factor `Input(k)`, `Mul`; the length is `2n - 1`.

**Range and errors:** Errors: InvalidInput for `n = 0` or a short `out`.

**Source:** none read; the word follows from the definition of the left bracketing.

## right_bracketing

**What it calculates:** the word `x0 (x1 (x2 ...))` of `n` factors.

**Steps the code does:** writes `Input(0)` to `Input(n-1)`, then `n - 1` times `Mul`; the length is `2n - 1`.

**Range and errors:** Errors: InvalidInput for `n = 0` or a short `out`.

**Source:** none read; the word follows from the definition of the right bracketing.

## balanced_bracketing

**What it calculates:** the bracketing that splits the factors in halves at every level.

**Steps the code does:** a recursive fill: a run of `n` factors gives a left run of `n / 2` and a right run of the rest, then `Mul`; one factor gives one `Input`.

**Range and errors:** Errors: InvalidInput for `n = 0` or a short `out`.

**Source:** none read; written here from the rule in the doc comment.

## bracketing_count

**What it calculates:** the number of bracketings of `n` factors, the Catalan number `C(n - 1)`.

**Equation:** `C(0) = 1, C(m + 1) = sum_{i=0..m} C(i) C(m - i)`.

**Steps the code does:** runs the Catalan recurrence with checked `u64` arithmetic; gives `None` for `n = 0` or on overflow.

**Range and errors:** Range: `n >= 1` and a count that fits `u64`.

**Source:** none read; the Catalan numbers are named in the module doc but no text was read for them.

## next_bracketing

**What it calculates:** the next bracketing word in the order of the module doc.

**Steps the code does:** checks that the word holds only `Input` and `Mul` and has the right shape; finds the next word in lexicographic order with `Input` before `Mul` (the last is the left bracketing, then it returns `false` and leaves the word); renumbers the inputs from left to right.

**Range and errors:** Errors: `ExpressionError` when the word is not a bracketing.

**Source:** none read; written here from the order given in the module doc.

## write_expression

**What it calculates:** the text of a postfix expression.

**Steps the code does:** checks the steps; rebuilds the tree with a stack of operand ranges; writes `x<k>`, `-a`, `conj(a)`, `inv(a)`, and for `*`, `+`, `-` the operands, with brackets around every operand that is a binary operation.

**Range and errors:** Errors: `ExpressionError` for an invalid expression or a failed write.

**Source:** none read; the text form is defined in the module doc.

## parse_expression

**What it calculates:** the postfix steps of a text expression.

**Steps the code does:** a recursive-descent reader: `*` binds tighter than `+` and `-`; brackets group; names `x<k>`, `-a`, `conj(a)`, `inv(a)`; a product of three factors without brackets gives an error that asks for brackets; text after the expression is an error.

**Range and errors:** Errors: `ExpressionError` with the byte position of the problem; a short `out` is an error.

**Source:** none read; the grammar is defined in the module doc.
