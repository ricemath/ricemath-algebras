# Methods of src/rotation.rs

Quaternions are `[w, x, y, z]`; a rotation acts as `q (0, v) q*`. Matrices are row-major 3 x 3. Angles are radians. Every quaternion input is first made a unit quaternion: divide by the largest `|q_i|` (zero gives InvalidInput), then by the length. A float that is not finite is InvalidInput; every operation is checked and an overflow is NoValue. No source was read for this module; the module doc names "quaternion and differential definitions" with `read: none`.

## rotate

**What it calculates:** the vector `v` rotated by `q`.

**Equation:** `R(q) v`.

**Steps the code does:** normalizes `q`; checks `v`; builds `R(q)` with `rotation_to_matrix`; multiplies matrix and vector with checked sums.

**Range and errors:** nonzero `q`, finite `v`.

**Derivation:** For a unit imaginary axis u, let q=cos(h)+u sin(h). Split a vector
v=v_parallel+w. The parallel component commutes with q and q q*=1, so it stays
fixed. For w perpendicular to u, the quaternion basis table gives uw=u cross w
and wu=-uw. Thus wq*=qw and q w q*=q^2 w=cos(2h)w+sin(2h)(u cross w).
This proves an active rotation by 2h. Equivalently, for q=(w,x) with vector x,
expansion gives R(q)v=(w^2-|x|^2)v+2x(x dot v)+2w(x cross v).
Substitution of each coordinate axis yields the matrix derived below, so matrix
multiplication in `rotate` implements the sandwich action. Normalizing a nonzero
input first makes the action independent of its positive scale and its sign.

## rotation_to_matrix

**What it calculates:** the matrix of the rotation of `q`.

**Equation:** with `q = (w, x, y, z)` unit: row 1 `[1 - 2(y^2 + z^2), 2(xy - wz), 2(xz + wy)]`, row 2 `[2(xy + wz), 1 - 2(x^2 + z^2), 2(yz - wx)]`, row 3 `[2(xz - wy), 2(yz + wx), 1 - 2(x^2 + y^2)]`.

**Steps the code does:** normalizes `q`; forms the six products `xx, yy, zz, xy, xz, yz` and `wx, wy, wz`; fills the nine entries with checked arithmetic.

**Range and errors:** nonzero `q`.

**Derivation:** Use R(q)v=(w^2-x^2-y^2-z^2)v+2(x,y,z)((x,y,z) dot v)
+2w((x,y,z) cross v), derived in [rotate](#rotate). For v=e_x, the coefficients
are (w^2+x^2-y^2-z^2, 2xy+2wz, 2xz-2wy). Since q is unit the first becomes
1-2(y^2+z^2). The e_y column is (2xy-2wz,1-2(x^2+z^2),2yz+2wx);
the e_z column is (2xz+2wy,2yz-2wx,1-2(x^2+y^2)). Placing these columns in
row-major order proves every code entry and the signs of the cross terms.

## rotation_from_matrix

**What it calculates:** a unit quaternion (with the sign chosen by the branch) of a rotation matrix.

**Steps the code does:** checks the entries are finite; checks `M M^T = I` within `128 eps` and `det M = 1` within `128 eps` (else InvalidInput `matrix`); forms the four candidates `1 + a + e + i`, `1 + a - e - i`, `1 - a + e - i`, `1 - a - e + i` (trace form, `a, e, i` the diagonal); takes the largest; `s = 2 sqrt(largest)`; the main component is `s / 4`, the other three are differences or sums of off-diagonal entries divided by `s`; normalizes.

**Range and errors:** proper rotation matrices only.

**Derivation:** Let the matrix entries be [a,b,c;d,e,f;g,h,i]. The forward map gives
1+a+e+i=4w^2, 1+a-e-i=4x^2, 1-a+e-i=4y^2, 1-a-e+i=4z^2.
It also gives h-f=4wx, c-g=4wy, d-b=4wz, b+d=4xy, c+g=4xz, f+h=4yz.
Choose the largest square: for a unit quaternion at least one is at least 1/4,
so its square root is a safe nonzero divisor. If that component is t>=0, the
code's s=2sqrt(4t^2)=4t and main=s/4=t; dividing the corresponding cross sums
by s reconstructs the other three components. This proves all four branches.
Orthogonality and positive determinant are the domain requirements for a proper
rotation, checked to 128 eps before extraction; normalization removes rounding
in the reconstructed quaternion. The output sign is chosen by the largest branch.

## from_axis_angle

**What it calculates:** the quaternion of the rotation by `angle` around `axis`.

**Equation:** `q = (cos(angle/2), sin(angle/2) u)`, `u` the unit axis.

**Steps the code does:** normalizes `axis` (zero gives InvalidInput); checks `angle`; `half = angle * 0.5`; `sin` and `cos` of `half`; multiplies the axis.

**Range and errors:** nonzero axis, finite angle.

**Definition:** the quaternion of a rotation about a unit axis by an angle is `(cos(angle/2), sin(angle/2) u)` by definition.

## to_axis_angle

**What it calculates:** the unit axis and the angle of a quaternion, with `w >= 0` made first.

**Equation:** `angle = 2 atan2(|(x, y, z)|, w)`, axis = `(x, y, z) / |(x, y, z)|`.

**Steps the code does:** normalizes `q`; negates it if `w < 0`; `|(x, y, z)|` by chained `hypot`; a zero length returns axis `[1, 0, 0]` and angle 0; otherwise normalizes the vector part and returns `2 atan2(length, w)`.

**Range and errors:** nonzero `q`. The angle is in `[0, pi]`.

**Derivation:** Normalize q and use R(q)=R(-q) to choose w>=0. The representation
q=(cos(h),u sin(h)) from [rotate](#rotate) then has h=atan2(|v|,w) in [0,pi/2].
For |v|>0 the unit axis is v/|v| and the rotation angle is 2h in [0,pi].
For |v|=0 it is the identity, whose axis is undetermined; the code chooses e_x
and angle zero. At w=0 either quaternion sign describes a valid half-turn axis.

## from_rotation_vector

**What it calculates:** the quaternion of a rotation vector (axis times angle).

**Steps the code does:** checks the vector; `angle = |vector|`; if `angle <= sqrt(eps)` the quaternion is `(1, x/2, y/2, z/2)` normalized; otherwise `from_axis_angle(vector, angle)`.

**Range and errors:** finite vectors.

**Derivation:** For vector V with theta=|V|>0, take u=V/theta and substitute
h=theta/2 into the axis rotation: q=(cos(theta/2), sin(theta/2)V/theta).
At theta=0 its limit is (1,0). The code uses this formula above sqrt(eps).
Below that threshold it normalizes (1,V/2). Its real factor is
(1+theta^2/4)^(-1/2)=1-theta^2/8+O(theta^4), and its vector factor is
1/2-theta^2/16+O(theta^4). The exact factors are 1-theta^2/8+O(theta^4)
and 1/2-theta^2/48+O(theta^4). Hence the approximation has vector error
O(theta^3) and real error O(theta^4), while keeping unit norm and avoiding
small-angle division. This derives the implemented approximation explicitly;
it is not an assertion that the shortcut is the exact exponential.

## to_rotation_vector

**What it calculates:** the rotation vector `angle * axis` of a quaternion.

**Steps the code does:** `to_axis_angle`, then each axis component times the angle.

**Range and errors:** as `to_axis_angle`.

**Derivation:** The principal axis and angle from [to_axis_angle](#to_axis_angle)
identify a rotation by theta about u, with theta in [0,pi]. Multiplying u by
theta returns the defining rotation vector. At the identity the arbitrary unit
axis is multiplied by zero, so the vector is zero. At a half-turn either axis
sign is a valid branch, inherited from the input quaternion.

## from_euler

**What it calculates:** the quaternion of three Euler angles in one of 12 orders.

**Equation:** fixed (extrinsic) axes, XYZ means `Rz(c) Ry(b) Rx(a)`; the quaternion is the product of the three axis quaternions, the first angle on the right.

**Steps the code does:** checks the angles; `axes(order)` gives the three axis indices (a repeated order uses the first axis again for the third angle); starts at `(1, 0, 0, 0)` and for each angle multiplies `from_axis_angle(axis, angle) * q`; normalizes.

**Range and errors:** finite angles.

**Derivation:** A rotation about axis i has quaternion q_i(theta) from the sandwich
proof in [rotate](#rotate). Associativity of quaternions gives
q_j(q_i v q_i*)q_j*=(q_j q_i)v(q_j q_i)*, so applying fixed-axis rotations
in the specified letter order requires left multiplication by each new axis
quaternion. Starting at 1, the loop therefore returns q_k(c)q_j(b)q_i(a)
(or q_i(c)q_j(b)q_i(a) for repeated axes). The twelve orders are defined by
the code's axis tuples; no intrinsic-axis convention or published order table
is assumed. Angles are dimensionless radians.

## to_euler

**Comparison:** differs from the supplied source summary for repeated-axis lock
angles (0 or pi, rather than plus or minus pi/2). This entry remains in the gap
list; the derivation below records the implemented rule without changing code.

**What it calculates:** three Euler angles and a lock flag.

**Steps the code does:** builds the matrix of `q`; for a proper order (all different axes) the middle angle is `atan2(-m_ki, hypot(m_ii, m_ji))`, for a repeated order `atan2(hypot(m_ij, m_ik), m_ii)`; the lock flag is set when the measure `hypot(...)` is at or below `16 eps`; then the first angle comes from `atan2` of matrix entries and the last angle is 0; when not locked both outer angles are from `atan2` of matrix entries; an odd order negates all three angles.

**Range and errors:** nonzero `q`.

**Derivation:** Derive the inverse by multiplying the fixed-axis matrices from
[from_euler](#from_euler). For an even distinct tuple (i,j,k), write
ca=cos(a), sa=sin(a), and likewise for b,c. In tuple coordinates the product is
[cc cb, cc sb sa-sc ca, cc sb ca+sc sa;
 sc cb, sc sb sa+cc ca, sc sb ca-cc sa;
 -sb, cb sa, cb ca]. Hence measure=hypot(m_ii,m_ji)=|cb|,
b=atan2(-m_ki,measure), a=atan2(m_kj,m_kk), c=atan2(m_ji,m_ii)
when measure is nonzero, with b chosen in [-pi/2,pi/2].
At cb=0 only a minus or plus c remains; choosing c=0 gives
atan2(-m_jk,m_jj) for that combined angle and preserves the matrix.

For an even repeated tuple the product R_i(c)R_j(b)R_i(a) is
[cb, sb sa, sb ca;
 sc sb, cc ca-sc cb sa, -cc sa-sc cb ca;
 -cc sb, sc ca+cc cb sa, -sc sa+cc cb ca]. Now measure=hypot(m_ij,m_ik)=|sb|,
b=atan2(measure,m_ii) in [0,pi], a=atan2(m_ij,m_ik), and
c=atan2(m_ji,-m_ki). At b=0 or pi, the only determined outer combination is
a+c or a-c; setting c=0 again leaves atan2(-m_jk,m_jj). Thus the packet's
middle-angle +/-pi/2 lock description applies to distinct axes only; repeated
orders lock at 0 or pi. An odd permutation reverses cross-product orientation,
so substitution in the axis matrices negates all three angles; this proves
the parity corrections and the negative middle range for odd repeated orders.
The implemented lock condition replaces zero measure by <=16 eps, making a
numerical choice near these singularities. These steps derive every branch.

## angle_between

**What it calculates:** the angle of the relative rotation of two quaternions.

**Equation:** `2 atan2(|v|, |w|)` for `a* b = (w, v)`.

**Steps the code does:** normalizes both; forms the product `conj(a) b`; `2 atan2(|(x, y, z)|, |w|)`.

**Range and errors:** result in `[0, pi]`; nonzero inputs.

**Derivation:** Applying the inverse of a and then b in quaternion coordinates gives
the relative quaternion a* b. The sandwich representation respects products,
so its principal angle measures relative rotation. If a* b=(w,v), replacing
its sign to make w>=0 leaves |v| unchanged, and [to_axis_angle](#to_axis_angle)
gives 2 atan2(|v|,|w|). The code takes the absolute real part instead of
negating every component, yielding exactly that value in [0,pi].

## slerp

**What it calculates:** the rotation at fraction `t` on the geodesic from `a` to `b`.

**Equation:** `a exp(t log(a* b))`.

**Steps the code does:** normalizes `a` and `b`; checks `t` in `[0, 1]` (InvalidInput `t`); the rotation vector of `conj(a) b` with `to_rotation_vector`, each component times `t`; `from_rotation_vector`; multiplies on the left by `a`; normalizes.

**Range and errors:** `t` in `[0, 1]`.

**Derivation:** Normalize a,b and write the shortest relative quaternion a* b, up to
sign, as cos(h)+u sin(h), 0<=h<=pi/2. Then c(t)=a(cos(th)+u sin(th)) has
c(0)=a and c(1)=b up to sign. Differentiating gives c'(t)=c(t)uh, whose
Euclidean norm is h because unit quaternion multiplication preserves norm.
Thus it traces the short great circle at constant speed. The relative rotation
vector is 2h u; scaling it by t and calling `from_rotation_vector` implements
this exponential construction. That function's normalized-linear shortcut
has the explicitly derived cubic small-angle error, so the implemented path is
an approximation to the exact geodesic at that threshold. Opposite quaternion
signs represent the same rotation and yield a zero relative angle; at a
half-turn either shortest path is valid. The code restricts t to [0,1].

## mean_rotation

**What it calculates:** the weighted mean rotation of unit quaternions.

**Equation:** the unit eigenvector of the largest eigenvalue of `sum w_i q_i q_i^T` (weights summing to 1).

**Steps the code does:** needs a nonempty slice and one finite nonnegative weight for each quaternion with a positive largest weight; scales the weights by the largest and by their sum; adds `w q q^T` into a 4 x 4 matrix; runs 32 sweeps of Jacobi rotations (a rotation is skipped when `|off| <= eps`); takes the eigenvector of the largest diagonal entry; normalizes.

**Range and errors:** InvalidInput `weights` for a length mismatch, a negative weight or no positive weight.

**Derivation:** For unit quaternions q,p the scalar part of q* p is q dot p.
The forward matrix has trace 4w^2-1, so
tr(R(q)^T R(p))=4(q dot p)^2-1. Expand the squared Frobenius distance:
||R(q)-R(p)||_F^2=3+3-2tr(R(q)^T R(p))=8-8(q dot p)^2.
Thus minimizing its nonnegative weighted sum is equivalent to maximizing
q^T A q on |q|=1, with A=sum_i w_i p_i p_i^T. A is real symmetric.
Writing q in an orthonormal eigenbasis gives q^T A q=sum lambda_i c_i^2
with sum c_i^2=1, whose maximum is the greatest eigenvalue. Any unit vector
in its eigenspace is a minimizer; its sign has no effect.
Scaling weights by their positive maximum and their sum multiplies the
objective by a positive constant, leaving this eigenspace unchanged.
The Jacobi helper uses an orthogonal two-coordinate rotation: the off-diagonal
entry of J^T A J is off cos(2theta)-(A_qq-A_pp)sin(2theta)/2, so
2theta=atan2(2 off,A_qq-A_pp) cancels it. The code accumulates J in the
vectors matrix and repeats 32 sweeps, then selects the largest diagonal entry
and normalizes its eigenvector. This is a finite-precision eigensolver, not an
exact diagonalization claim; repeated largest eigenvalues permit multiple means.

## rotate_u

**What it calculates:** `R(q) v` and a 3 x 3 covariance of the result.

**Equation:** `C = R C_v R^T + [y]x C_q [y]x^T`, `y = R v`, `[y]x` the skew matrix of `y`; `C_q` is the covariance of a left perturbation of the rotation.

**Steps the code does:** normalizes `q`; validates both covariances (finite, symmetric within `128 eps`, positive semidefinite by a scaled Cholesky test); rotates `v`; builds the skew matrix of the result; adds the two sandwiches.

**Range and errors:** InvalidInput `cq` or `cv` for a bad covariance.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. Let a small left perturbation of the rotation be R -> (1+[e]x) R with e the turn vector and C_q its covariance. Then y=R v gives, to first order, y+[e]x y+R dv=y-[y]x e+R dv, since e x y=-(y x e). The Jacobian with respect to e is -[y]x and with respect to v it is R. With independent e and v: C=R C_v R^T+[y]x C_q [y]x^T (the sign does not change a sandwich). The code normalizes q first (the rotation does not depend on the scale), checks that both covariances are symmetric and positive semidefinite, and adds the two sandwiches.


## compose_u

**What it calculates:** the product rotation `a b` and its covariance.

**Equation:** `C = C_a + R(a) C_b R(a)^T` (left perturbations).

**Steps the code does:** normalizes both; validates both covariances; the product quaternion normalized; the sum of `C_a` and the sandwich of `C_b` with `R(a)`.

**Range and errors:** as `rotate_u`.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. Let R_a and R_b be rotations with left perturbations e_a and e_b: R_a -> (1+[e_a]x) R_a and R_b -> (1+[e_b]x) R_b. The product is (1+[e_a]x) R_a (1+[e_b]x) R_b=(1+[e_a]x)(1+[R_a e_b]x) R_a R_b, because R [e]x R^T=[R e]x. To first order the left perturbation of the product is e=e_a+R_a e_b. With e_a and e_b independent: C=C_a+R(a) C_b R(a)^T. The code normalizes both quaternions, checks the covariances and forms the product quaternion normalized.


## inverse_rotation_u

**What it calculates:** the inverse rotation `q*` and its covariance.

**Equation:** `C = R(q*) C_q R(q*)^T`.

**Steps the code does:** normalizes `q`; validates the covariance; conjugates; sandwiches the covariance with the matrix of the inverse.

**Range and errors:** as `rotate_u`.

**Derivation:** First-order propagation: for y=f(x) with x of mean x0 and covariance C, the Taylor form y(x0+d)=f(x0)+J d+O(|d|^2) gives the covariance E[(J d)(J d)^T]=J C J^T; independent inputs have zero cross covariance, so the terms add. For R -> (1+[e]x) R the inverse is R^T (1+[e]x)^T=R^T (1-[e]x) to first order, and R^T [e]x R=[R^T e]x gives (1-[R^T e]x) R^T, a left perturbation e'=-R^T e of R^T. Then C=R^T C_q R (a sandwich with the matrix of q*; the sign does not matter). The code conjugates the unit quaternion and sandwiches the covariance with the matrix of the inverse.

