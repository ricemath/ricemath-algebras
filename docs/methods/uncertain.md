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
