# Methods of src/split_quaternion.rs

The algebra is `Signature::SPLIT_QUATERNION`. The matrices are row-major 2 x 2.

## split_quaternion_to_matrix

**What it calculates:** the real 2 x 2 matrix of a split quaternion.

**Equation:** `[q_0 + q_3, q_1 + q_2, q_2 - q_1, q_0 - q_3]`.

**Steps the code does:** checks `q`; four checked sums or differences.

**Range and errors:** finite floats or `i64`; overflow is NoValue.

**Derivation:** The images of (1,i,j,k) are I, A=[[0,1],[-1,0]],
B=[[0,1],[1,0]], C=[[1,0],[0,-1]]. Direct multiplication gives A^2=-I,
B^2=C^2=I, AB=C=-BA, BC=-A=-CB, and CA=B=-AC. This is precisely the
basis table of the signature (-1,+1). By bilinearity, the linear map preserves
all products. Combining q_0 I+q_1 A+q_2 B+q_3 C gives the four code entries.
Its determinant is (q_0+q_3)(q_0-q_3)-(q_1+q_2)(q_2-q_1)
=q_0^2+q_1^2-q_2^2-q_3^2, the signature norm. The inverse below proves bijectivity.

## split_quaternion_from_matrix

**What it calculates:** the split quaternion of a real 2 x 2 matrix.

**Equation:** `[(m_0 + m_3)/2, (m_1 - m_2)/2, (m_1 + m_2)/2, (m_0 - m_3)/2]`.

**Steps the code does:** checks `m`; each sum or difference is checked, then multiplied by one half with a check.

**Range and errors:** floats only; intermediate overflow is NoValue.

**Derivation:** Set a=q_0+q_3, b=q_1+q_2, c=q_2-q_1, d=q_0-q_3
from the forward map. Adding and subtracting gives a+d=2q_0, b-c=2q_1,
b+c=2q_2 and a-d=2q_3. Division by two yields exactly the returned coefficients,
so the maps are inverse on every real 2 by 2 matrix, without a determinant
restriction. The code checks sums before halving, so intermediate overflow can
be an error even when the final coefficient would fit.

## split_quaternion_kind

**What it calculates:** the sign of the vector norm `q_1^2 - q_2^2 - q_3^2`.

**Steps the code does:** checks `q`; checked squares of `q_1`, `q_2`, `q_3`; checked `q_1^2 - q_2^2 - q_3^2`; compares with zero: 1, -1 or 0.

**Range and errors:** overflow is NoValue; `q_0` is checked but not used. Floats near a null vector depend on rounding.

**Definition:** the kind is 1 (elliptic), 0 (parabolic) or -1 (hyperbolic) as the vector norm is positive, zero or negative, by definition.
