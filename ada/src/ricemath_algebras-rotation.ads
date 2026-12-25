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
   function Compose_U (A : Quat; CA : Mat3; B : Quat; CB : Mat3)
      return Quat_Cov_Result;
   --  The inverse rotation of Q: the conjugate and R^T C R.
   --  Invalid_Input names q or covariance_q.
   function Inverse_Rotation_U (Q : Quat; CQ : Mat3)
      return Quat_Cov_Result;
end Ricemath_Algebras.Rotation;
