# Methods of src/uncertainty.rs

All functions use first-order propagation `C_out = J C J^T` in `f64`, with the Jacobian `J` of the function. An input has one standard deviation for each component (independent) or a covariance matrix; different inputs are independent. Inputs are checked for finite values; a standard deviation must be finite and not negative; a covariance must be symmetric (relative `1e-9`) with `|c_ij|^2 <= c_ii c_jj (1 + 1e-9)`; else InvalidInput (`std_dev`). `cov` needs `n * n` values (InvalidInput `cov`).

## std_devs

**What it calculates:** the standard uncertainty of each component from a covariance matrix.

**Equation:** `out_i = sqrt(cov_ii)`.

**Steps the code does:** `cov` shorter than `n * n` or `out` shorter than `n` gives InvalidInput; for each `i` takes the diagonal entry, `sqrt` if it is above zero, else 0.

**Range and errors:** a negative or zero variance gives 0.

**Definition:** the standard uncertainty is the square root of the variance, the diagonal entry of the covariance matrix.

## mul_u

**What it calculates:** the product `a b` and the covariance of its components.

**Equation:** `C = R_b C_a R_b^T + L_a C_b L_a^T`; `R_b` and `L_a` are the right and left multiplication matrices of `crate::matrix`.

**Steps the code does:** loads `a`, `b` and their covariances in `f64`; `cd::mul` gives the value; builds `R_b`, forms `R_b C_a R_b^T`; builds `L_a`, adds `L_a C_b L_a^T`; stores the result as `T`.

**Range and errors:** the errors of `cd::mul`; the second-order term of the variance is left out.

**Source:** the formula `C_out = J C J^T` is first-order propagation of uncertainty; no source was read and it is not derived here.

## norm_u

**What it calculates:** the norm `N(a)` and the variance of the norm.

**Equation:** `var = g C_a g^T` with `g_i = 2 w_i a_i`, `w_i` the weight of the basis element `e_i` (`sig.weight(i)`).

**Steps the code does:** loads `a`; `cd::norm` gives the value; builds the row `g`; the 1 x n sandwich with `C_a`; stores one value in `cov`.

**Range and errors:** the errors of `cd::norm`.

**Source:** as `mul_u`; the gradient of `N(a) = sum w_i a_i^2` is stated by the module doc and is not derived here.

## inverse_u

**What it calculates:** `a^-1` and its covariance.

**Equation:** `C = J C_a J^T` with `J = -R_{a^-1} L_{a^-1}`.

**Steps the code does:** loads `a`; `division::inverse` gives the value; computes `a^-1` again in `f64`; builds `L` and `R` of it; `J = -R L` by a matrix product; sandwich with `C_a`.

**Range and errors:** the errors of `division::inverse` (zero element is NoValue).

**Source:** as `mul_u`; the Jacobian of the inverse is not derived here.

## div_right_u

**What it calculates:** `a b^-1` and its covariance.

**Equation:** `C = R_{b^-1} C_a R_{b^-1}^T + (L_a J_inv) C_b (L_a J_inv)^T`, `J_inv` the Jacobian of the inverse.

**Steps the code does:** loads both inputs; `division::div_right` gives the value; `b^-1` in `f64`; first term with `R_{b^-1}`; `J_inv` as in `inverse_u`; second term with `L_a J_inv`.

**Range and errors:** the errors of `div_right`.

**Source:** as `mul_u`; not derived here.

## div_left_u

**What it calculates:** `b^-1 a` and its covariance.

**Equation:** `C = L_{b^-1} C_a L_{b^-1}^T + (R_a J_inv) C_b (R_a J_inv)^T`.

**Steps the code does:** as `div_right_u`, with `division::div_left`, `L_{b^-1}` and `R_a`.

**Range and errors:** the errors of `div_left`.

**Source:** as `mul_u`; not derived here.

## exp_u

**What it calculates:** `exp(a)` and its covariance.

**Equation:** `C = J C_a J^T`, `J` a central difference of `exp` in `f64`.

**Steps the code does:** loads `a`; the value from `exp_log::exp` in `T`; for each component `k`, step `h = 6e-6 max(1, max |a_i|)`, `exp` at `a + h e_k` and `a - h e_k` in `f64`, column `k` = `(f+ - f-) / (2 h)`; sandwich with `C_a`.

**Range and errors:** the errors of `exp`. The difference quotient has a truncation error that is not bounded here.

**Source:** as `mul_u`; the step size is a choice of the code, not a published value.

## ln_u

**What it calculates:** `ln(a)` and its covariance.

**Equation:** as `exp_u`, with `exp_log::ln`.

**Steps the code does:** as `exp_u`.

**Range and errors:** the errors of `ln`.

**Source:** as `exp_u`.

## evaluate_u_work_len

**What it calculates:** the length of the `f64` work buffer of `evaluate_u`.

**Equation:** `depth n + (depth + 1) n k n`, with `n = sig.dim()`, `k` the number of inputs and `depth` the stack depth of the expression.

**Steps the code does:** `check_expression` gives the depth (an error is InvalidInput `steps`); computes the sum.

**Range and errors:** InvalidInput for a bad expression.

**Definition:** the size is the room for `depth` value vectors of `n` entries and `depth + 1` Jacobians of `n` by `k n`, as the code lays them out.

## evaluate_u

**What it calculates:** the value of an expression and the covariance of its components.

**Equation:** `C = sum_i J_i C_i J_i^T`, `J_i` the block of the Jacobian for input `i`.

**Steps the code does:** checks the expression, the number of uncertainties (one for each input), `work` (at least `evaluate_u_work_len`), `cov`, inputs and uncertainties; `expression::evaluate` gives the value; then runs the steps with a stack of values and Jacobians: Input pushes the identity block; Add and Sub add or subtract the Jacobians; Mul and Inv, Neg, Conj apply the Jacobian rules with the matrices of `crate::matrix`; at the end sums the sandwiches of the input blocks.

**Range and errors:** errors of the expression and of its steps.

**Source:** as `mul_u`; the step rules are not derived here. An input that occurs twice is one variable.
