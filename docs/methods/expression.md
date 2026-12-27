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

**Derivation:** Definition: the left bracketing of n factors is ((x0 x1) x2) ... x_{n-1}. Its postfix word is Input(0), Input(1), Mul, and for each next factor Input(k), Mul. It has n inputs and n-1 products, so its length is 2n-1. For n=1 it is Input(0) alone; n=0 is InvalidInput, and a buffer shorter than 2n-1 is InvalidInput.


## right_bracketing

**What it calculates:** the word `x0 (x1 (x2 ...))` of `n` factors.

**Steps the code does:** writes `Input(0)` to `Input(n-1)`, then `n - 1` times `Mul`; the length is `2n - 1`.

**Range and errors:** Errors: InvalidInput for `n = 0` or a short `out`.

**Derivation:** Definition: the right bracketing of n factors is x0 (x1 (x2 ... x_{n-1})). Its postfix word is Input(0) to Input(n-1), then n-1 times Mul: each Mul combines the top two entries, which first gives x_{n-2} x_{n-1}, then x_{n-3}(...) and so on. The length is 2n-1. n=0 and a short buffer are InvalidInput.


## balanced_bracketing

**What it calculates:** the bracketing that splits the factors in halves at every level.

**Steps the code does:** a recursive fill: a run of `n` factors gives a left run of `n / 2` and a right run of the rest, then `Mul`; one factor gives one `Input`.

**Range and errors:** Errors: InvalidInput for `n = 0` or a short `out`.

**Derivation:** Definition: a run of n factors with n=1 is one Input; with n>1 it is the balanced word of the left run of n/2 factors (rounded down), then the balanced word of the right run of the other factors, then Mul. The recursion ends because both runs are shorter, each run has a word of length 2m-1, and the total is (2 (n/2)-1)+(2 (n-n/2)-1)+1=2n-1. n=0 and a short buffer are InvalidInput.


## bracketing_count

**What it calculates:** the number of bracketings of `n` factors, the Catalan number `C(n - 1)`.

**Equation:** `C(0) = 1, C(m + 1) = sum_{i=0..m} C(i) C(m - i)`.

**Steps the code does:** runs the Catalan recurrence with checked `u64` arithmetic; gives `None` for `n = 0` or on overflow.

**Range and errors:** Range: `n >= 1` and a count that fits `u64`.

**Derivation:** A bracketing of m+1 factors has a last product: the first i+1 factors are bracketed, giving C(i) ways, and the other m-i factors are bracketed, giving C(m-i) ways, for i from 0 to m; the last product is determined by i, so the cases are disjoint and C(m+1)=sum_{i=0..m} C(i) C(m-i), with C(0)=1 for one factor. These are the Catalan numbers, and n factors have C(n-1) bracketings. The code runs this recurrence with checked u64 arithmetic and returns None for n=0 or on overflow.


## next_bracketing

**What it calculates:** the next bracketing word in the order of the module doc.

**Steps the code does:** checks that the word holds only `Input` and `Mul` and has the right shape; finds the next word in lexicographic order with `Input` before `Mul` (the last is the left bracketing, then it returns `false` and leaves the word); renumbers the inputs from left to right.

**Range and errors:** Errors: `ExpressionError` when the word is not a bracketing.

**Derivation:** Definition: the words are ordered lexicographically with Input before Mul, and the last word is the left bracketing (Input Input Mul Input Mul ...). A valid word has the shape of a postfix bracketing: the running count (Input +1, Mul -1) is at least 1 after the first Input and ends at 1. The next word: find the last place where the word has Input and the letter can be changed to Mul with a valid prefix, change it, and fill the rest with the smallest valid completion (Input first as often as the shape allows, then Mul). Positions after the changed place are least-first, so no word lies between the old word and the new one; if no place can increase, the word is the last one and the function returns false and leaves the word. The inputs are then numbered 0 to n-1 from left to right.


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
