# Methods of src/split_quaternion.rs

The algebra is `Signature::SPLIT_QUATERNION`. The matrices are row-major 2 x 2.

## split_quaternion_to_matrix

**What it calculates:** the real 2 x 2 matrix of a split quaternion.

**Equation:** `[q_0 + q_3, q_1 + q_2, q_2 - q_1, q_0 - q_3]`.

**Steps the code does:** checks `q`; four checked sums or differences.

**Range and errors:** finite floats or `i64`; overflow is NoValue.

**Source:** no source was read. That the map keeps products and that the determinant is the norm is stated by the module doc and is not derived here.

## split_quaternion_from_matrix

**What it calculates:** the split quaternion of a real 2 x 2 matrix.

**Equation:** `[(m_0 + m_3)/2, (m_1 - m_2)/2, (m_1 + m_2)/2, (m_0 - m_3)/2]`.

**Steps the code does:** checks `m`; each sum or difference is checked, then multiplied by one half with a check.

**Range and errors:** floats only; intermediate overflow is NoValue.

**Source:** no source was read. It is the inverse of the map above by algebra that is not written out here.

## split_quaternion_kind

**What it calculates:** the sign of the vector norm `q_1^2 - q_2^2 - q_3^2`.

**Steps the code does:** checks `q`; checked squares of `q_1`, `q_2`, `q_3`; checked `q_1^2 - q_2^2 - q_3^2`; compares with zero: 1, -1 or 0.

**Range and errors:** overflow is NoValue; `q_0` is checked but not used. Floats near a null vector depend on rounding.

**Definition:** the kind is 1 (elliptic), 0 (parabolic) or -1 (hyperbolic) as the vector norm is positive, zero or negative, by definition.
