--  Conversions between quaternions, matrices, axis and angle, rotation
--  vectors and Euler angles. Port of src/rotation.rs.
--  Quaternions are (w, x, y, z). Matrices are row-major. Angles are radians.
--  The arithmetic runs in Long_Float and the result is rounded to Real.


with Ricemath_Algebras.Errors;

generic
   type Real is digits <>;
package Ricemath_Algebras.Rotation with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;
   type Quat is array (1 .. 4) of Real;
   type Vec3 is array (1 .. 3) of Real;
   type Mat3 is array (1 .. 9) of Real;
   type Quat_Result is record
      Item : Quat := [others => 0.0];
      Err  : Error;
   end record;
   type Vec_Result is record
      Item : Vec3 := [others => 0.0];
      Err  : Error;
   end record;
   type Mat_Result is record
      Item : Mat3 := [others => 0.0];
      Err  : Error;
   end record;
   type Angle_Result is record
      Item : Real := 0.0;
      Err  : Error;
   end record;
   type Quat_Cov_Result is record
      Item : Quat := [others => 0.0];
      Cov  : Mat3 := [others => 0.0];
      Err  : Error;
   end record;
   --  Quaternions are [w, x, y, z]; a quaternion is scaled to length 1 first.
   --  Errors: Invalid_Input names q, v, axis, angle, a, b or t for a zero
   --  or nonfinite input (t also outside 0 .. 1); No_Value on overflow.
   --  The active rotation matrix of q, row-major. Unit 1.
   function Rotation_To_Matrix (Q : Quat) return Mat_Result;
   --  The vector V turned by the rotation of q. Unit of v.
   function Rotate (Q : Quat; V : Vec3) return Vec_Result;
   --  The quaternion of the turn by Angle (radians) about Axis. Unit 1.
   function From_Axis_Angle (Axis : Vec3; Angle : Real) return Quat_Result;
   --  The shortest angle between two rotations, in radians, 0 .. pi.
   function Angle_Between (A, B : Quat) return Angle_Result;
   --  The point T (0 .. 1) on the shortest arc from A to B. Unit 1.
   function Slerp (A, B : Quat; T : Real) return Quat_Result;
   --  Composes the rotations A B (B acts first) with the covariances CA and
   --  CB (row-major, symmetric, positive semidefinite). Item is the unit
   --  product, Cov is CA + Ra CB Ra^T. Invalid_Input names a, ca, b or cb.
   function Compose_U
     (A : Quat; CA : Mat3; B : Quat; CB : Mat3) return Quat_Cov_Result;
   --  The inverse rotation of Q: the conjugate and R^T C R.
   --  Invalid_Input names q or covariance_q.
   function Inverse_Rotation_U (Q : Quat; CQ : Mat3) return Quat_Cov_Result;

   type Quad is array (1 .. 4) of Real;
   type Mat9 is array (1 .. 9) of Real;
   type Quad_Array is array (Positive range <>) of Quad;
   type Real_Array is array (Positive range <>) of Real;

   --  A fixed-axis (extrinsic) sequence, applied in the order of its letters.
   type Euler_Order is
     (XYZ, XZY, YXZ, YZX, ZXY, ZYX, XYX, XZX, YXY, YZY, ZXZ, ZYZ);

   type Quad_Result is record
      Item : Quad := [others => 0.0];
      Err  : Error;
   end record;

   type Vec3_Result is record
      Item : Vec3 := [others => 0.0];
      Err  : Error;
   end record;

   type Axis_Angle_Result is record
      Axis  : Vec3 := [others => 0.0];
      Angle : Real := 0.0;
      Err   : Error;
   end record;

   type Euler_Result is record
      Angles : Vec3 := [others => 0.0];
      Locked : Boolean := False;
      Err    : Error;
   end record;

   --  Errors: Invalid_Input names the argument (matrix, q, vector, angles,
   --  quaternions, weights); No_Value when a result is not finite.

   --  Unit quaternion of a proper rotation matrix. The residuals of
   --  M*M^T-I and det(M)-1 must be at most 128 epsilon of Real
   --  (Real'Model_Epsilon); else Invalid_Input matrix.
   function Rotation_From_Matrix (Matrix : Mat9) return Quad_Result;

   --  Unit axis and angle in [0, 2*pi]. The identity gives (1, 0, 0) and 0.
   function To_Axis_Angle (Q : Quad) return Axis_Angle_Result;

   --  Exponential of a rotation vector: the direction is the axis and
   --  the length is the angle.
   function From_Rotation_Vector (Vector : Vec3) return Quad_Result;

   --  Principal rotation vector, with length at most pi.
   function To_Rotation_Vector (Q : Quad) return Vec3_Result;

   --  Fixed-axis Euler rotation as a unit quaternion.
   function From_Euler (Angles : Vec3; Order : Euler_Order) return Quad_Result;

   --  Euler angles and the gimbal-lock flag. At lock the third angle is zero.
   function To_Euler (Q : Quad; Order : Euler_Order) return Euler_Result;

   --  Weighted mean: the largest eigenvector of sum w*q*q^T. One nonnegative
   --  weight per quaternion, positive sum; the sign of a quaternion has no
   --  effect. Invalid_Input weights for a bad weight list.
   function Mean_Rotation
     (Quaternions : Quad_Array; Weights : Real_Array) return Quad_Result;
end Ricemath_Algebras.Rotation;
