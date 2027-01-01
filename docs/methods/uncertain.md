# Methods of src/uncertain.rs

The value of each form is the result of the plain function, bit for bit.

## split_from_polar_u

**What it calculates:** `[rho cosh phi, rho sinh phi]` and the standard deviation of each component.

**Equation:** `s_c^2=(cosh phi s_rho)^2+(rho sinh phi s_phi)^2` and `s_s^2=(sinh phi s_rho)^2+(rho cosh phi s_phi)^2`.

**Steps the code does:** calls the plain function `split_from_polar` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_powf_u

**What it calculates:** the dual power `x^p` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_powf` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## from_axis_angle_u

**What it calculates:** the unit quaternion of an axis and an angle, and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `from_axis_angle` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## slerp_u

**What it calculates:** the spherical interpolation of two quaternions and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `slerp` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_sin_u

**What it calculates:** the dual `dual_sin` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_sin` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_cos_u

**What it calculates:** the dual `dual_cos` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_cos` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_sinh_u

**What it calculates:** the dual `dual_sinh` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_sinh` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_cosh_u

**What it calculates:** the dual `dual_cosh` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_cosh` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_atan_u

**What it calculates:** the dual `dual_atan` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_atan` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_sqrt_u

**What it calculates:** the dual `dual_sqrt` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_sqrt` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_asin_u

**What it calculates:** the dual `dual_asin` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_asin` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_acos_u

**What it calculates:** the dual `dual_acos` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_acos` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_asinh_u

**What it calculates:** the dual `dual_asinh` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_asinh` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_acosh_u

**What it calculates:** the dual `dual_acosh` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_acosh` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_atanh_u

**What it calculates:** the dual `dual_atanh` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_atanh` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_exp_m1_u

**What it calculates:** the dual `dual_exp_m1` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_exp_m1` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## dual_ln_1p_u

**What it calculates:** the dual `dual_ln_1p` and the standard deviation of each component.

**Equation:** slopes of the plain function by central difference.

**Steps the code does:** calls the plain function `dual_ln_1p` for the value; `numeric_slope::std_devs` varies one input at a time and combines the parts with `hypot`.

**Range and errors:** the errors of the plain function; no single finite slope gives an Unavailable error.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and independent inputs of standard deviation s_i, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives var(y)=sum (df/dx_i s_i)^2. The slopes df/dx_i come from checked central differences (`numeric_slope`); a corner, a step or an infinite slope gives an error.

## conj_u

**What it calculates:** the conjugate of an element and the standard deviation of each coefficient.

**Equation:** conj(a)_0 = a_0 and conj(a)_i = -a_i; the map is linear with slopes +1 and -1.

**Steps the code does:** checks the input and output sizes, copies the scalar coefficient, negates each vector coefficient, and copies each input standard deviation. This is the same linear map as `cd::conj`, without a work buffer.

**Range and errors:** the errors of the plain function for the sizes.

**Derivation:** First-order propagation: the slopes are exactly +1 or -1, so var(y_i)=s_i^2.

## dual_tan_u

**What it calculates:** `dual_tan` with a marginal standard deviation for independent measured inputs.

**Equation:** f' = 1 + tan(a)^2; f'' = 2 tan(a) f'.

**Steps the code does:** obtains the value from the plain function, then combines analytic derivative contributions with `hypot`. Large forms use caller workspace for the real inputs.

**Range and errors:** the errors of the plain function, buffer size errors, and checked propagation overflow.

**Derivation:** The first-order Taylor expansion gives var(y) = sum_i (df/dx_i s_i)^2. For a dual function the Jacobian rows are (f', 0) and (b f'', f'). For conjugation each marginal deviation is unchanged; norm weights have magnitude one, so their signs vanish in the variance. No external source text was read; locator: missing.

## dual_tanh_u

**What it calculates:** `dual_tanh` with a marginal standard deviation for independent measured inputs.

**Equation:** f' = sech(a)^2; f'' = -2 tanh(a) f'.

**Steps the code does:** obtains the value from the plain function, then combines analytic derivative contributions with `hypot`. Large forms use caller workspace for the real inputs.

**Range and errors:** the errors of the plain function, buffer size errors, and checked propagation overflow.

**Derivation:** The first-order Taylor expansion gives var(y) = sum_i (df/dx_i s_i)^2. For a dual function the Jacobian rows are (f', 0) and (b f'', f'). For conjugation each marginal deviation is unchanged; norm weights have magnitude one, so their signs vanish in the variance. No external source text was read; locator: missing.

## conj_large_u

**What it calculates:** `conj_large` with a marginal standard deviation for independent measured inputs.

**Equation:** each coefficient has derivative +1 or -1.

**Steps the code does:** obtains the value from the plain function, then combines analytic derivative contributions with `hypot`. Large forms use caller workspace for the real inputs.

**Range and errors:** the errors of the plain function, buffer size errors, and checked propagation overflow.

**Derivation:** The first-order Taylor expansion gives var(y) = sum_i (df/dx_i s_i)^2. For a dual function the Jacobian rows are (f', 0) and (b f'', f'). For conjugation each marginal deviation is unchanged; norm weights have magnitude one, so their signs vanish in the variance. No external source text was read; locator: missing.

## norm_large_u

**What it calculates:** `norm_large` with a marginal standard deviation for independent measured inputs.

**Equation:** the derivative in coefficient i is 2 w_i a_i.

**Steps the code does:** obtains the value from the plain function, then combines analytic derivative contributions with `hypot`. Large forms use caller workspace for the real inputs.

**Range and errors:** the errors of the plain function, buffer size errors, and checked propagation overflow.

**Derivation:** The first-order Taylor expansion gives var(y) = sum_i (df/dx_i s_i)^2. For a dual function the Jacobian rows are (f', 0) and (b f'', f'). For conjugation each marginal deviation is unchanged; norm weights have magnitude one, so their signs vanish in the variance. No external source text was read; locator: missing.
