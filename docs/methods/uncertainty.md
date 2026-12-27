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

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. The map a -> a b is linear with the matrix R_b (the right multiplication matrix), and b -> a b is linear with L_a, so J_a=R_b and J_b=L_a and the only neglected part is the product d_a d_b of the two errors (second order). Hence C=R_b C_a R_b^T+L_a C_b L_a^T. The code builds R_b and L_a with `crate::matrix` and does the two sandwiches in f64.


## norm_u

**What it calculates:** the norm `N(a)` and the variance of the norm.

**Equation:** `var = g C_a g^T` with `g_i = 2 w_i a_i`, `w_i` the weight of the basis element `e_i` (`sig.weight(i)`).

**Steps the code does:** loads `a`; `cd::norm` gives the value; builds the row `g`; the 1 x n sandwich with `C_a`; stores one value in `cov`.

**Range and errors:** the errors of `cd::norm`.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. N(a)=sum w_i a_i^2, so dN/da_i=2 w_i a_i; the Jacobian is the row g with g_i=2 w_i a_i and the variance is g C_a g^T, a single number.


## inverse_u

**What it calculates:** `a^-1` and its covariance.

**Equation:** `C = J C_a J^T` with `J = -R_{a^-1} L_{a^-1}`.

**Steps the code does:** loads `a`; `division::inverse` gives the value; computes `a^-1` again in `f64`; builds `L` and `R` of it; `J = -R L` by a matrix product; sandwich with `C_a`.

**Range and errors:** the errors of `division::inverse` (zero element is NoValue).

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. In an alternative algebra let x=a^-1=a*/N(a) and t=a+a*. Then a^2-t a+N=0 and the left alternative law give a*(a y)=(t a-a^2) y=N(a) y, so x(a y)=y. Differentiate a x=1: da x+a dx=0; apply x on the left: dx=-x(da x). As matrices dx=-R_x L_x da (x(da x) has no bracket problem by flexibility), so J=-R_{a^-1} L_{a^-1}, as the code builds it from the inverse in f64; C=J C_a J^T. This derivation is for alternative signatures (to dimension 8); for the sedenions the code uses the same matrix, which is not proved here to be the derivative.


## div_right_u

**What it calculates:** `a b^-1` and its covariance.

**Equation:** `C = R_{b^-1} C_a R_{b^-1}^T + (L_a J_inv) C_b (L_a J_inv)^T`, `J_inv` the Jacobian of the inverse.

**Steps the code does:** loads both inputs; `division::div_right` gives the value; `b^-1` in `f64`; first term with `R_{b^-1}`; `J_inv` as in `inverse_u`; second term with `L_a J_inv`.

**Range and errors:** the errors of `div_right`.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. The quotient a b^-1 is the product of a and x=b^-1. The map a -> a x is linear with the matrix R_x; for b the chain rule gives d(a x)=a dx=L_a J_inv db with J_inv the Jacobian of [inverse_u](#inverse_u). Independent a and b: C=R_x C_a R_x^T+(L_a J_inv) C_b (L_a J_inv)^T. The code forms both blocks with `crate::matrix` and sums the two sandwiches. The limit of inverse_u (alternative signatures) applies.


## div_left_u

**What it calculates:** `b^-1 a` and its covariance.

**Equation:** `C = L_{b^-1} C_a L_{b^-1}^T + (R_a J_inv) C_b (R_a J_inv)^T`.

**Steps the code does:** as `div_right_u`, with `division::div_left`, `L_{b^-1}` and `R_a`.

**Range and errors:** the errors of `div_left`.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. The quotient b^-1 a is the product of x=b^-1 and a. The map a -> x a is linear with the matrix L_x; for b the chain rule gives d(x a)=dx a=R_a J_inv db. Independent a and b: C=L_x C_a L_x^T+(R_a J_inv) C_b (R_a J_inv)^T, with J_inv of [inverse_u](#inverse_u), whose limit (alternative signatures) applies.


## exp_u

**What it calculates:** `exp(a)` and its covariance.

**Equation:** `C = J C_a J^T`, `J` a central difference of `exp` in `f64`.

**Steps the code does:** loads `a`; the value from `exp_log::exp` in `T`; for each component `k`, step `h = 6e-6 max(1, max |a_i|)`, `exp` at `a + h e_k` and `a - h e_k` in `f64`, column `k` = `(f+ - f-) / (2 h)`; sandwich with `C_a`.

**Range and errors:** the errors of `exp`. The difference quotient has a truncation error that is not bounded here.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. The code takes J by central differences of exp in f64: column k=(f(a+h e_k)-f(a-h e_k))/(2h). By the Taylor expansion of f at a the quotient equals the partial derivative plus h^2 times the third derivative over 6 (the even terms cancel), so the truncation error is of order h^2; the step h=6e-6 max(1,max|a_i|) is a choice of the code that keeps this error and the rounding error eps/h small together. The value is exp(a) in T; the covariance is J C_a J^T.


## ln_u

**What it calculates:** `ln(a)` and its covariance.

**Equation:** as `exp_u`, with `exp_log::ln`.

**Steps the code does:** as `exp_u`.

**Range and errors:** the errors of `ln`.

**Derivation:** The same derivation as [exp_u](#exp_u) with f=ln: the Jacobian is the central difference of ln in f64, with truncation error of order h^2, and C=J C_a J^T.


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

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. An expression is a postfix program over the inputs. The value stack holds for each partial result its value v and its Jacobian J_v with respect to all inputs (the identity block for an input). Rules: Add and Sub: J=J_a +- J_b (linear). Neg and Conj: J=-J_a, or K J_a with K the diagonal matrix of the conjugation signs (linear). Mul: v=a b, dv=R_b da+L_a db, so J=R_b J_a+L_a J_b (product rule of [mul_u](#mul_u)). Inv: dv=-v da v, so J=-R_v L_v J_a ([inverse_u](#inverse_u)). By induction on the program, the Jacobian on the stack is the Jacobian of the partial result with respect to the inputs (chain rule). At the end C=sum_i J_i C_i J_i^T for the independent inputs. An input that occurs twice is one variable: its identity block enters at both places and the chain rule adds the two paths.

