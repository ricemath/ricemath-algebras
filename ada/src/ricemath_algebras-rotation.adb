with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Algebras.Long_Float_Types;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Rotation is
   package F is new Ricemath_Algebras.Real_Types (Real);
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Arithmetic_Failure : exception;

   Name_Q     : aliased constant String := "q";
   Name_V     : aliased constant String := "v";
   Name_Axis  : aliased constant String := "axis";
   Name_Angle : aliased constant String := "angle";
   Name_A     : aliased constant String := "a";
   Name_B     : aliased constant String := "b";
   Name_T     : aliased constant String := "t";
   Bad_Finite : aliased constant String := "must be finite";
   Bad_Zero   : aliased constant String := "must have nonzero length";
   Bad_Range  : aliased constant String := "must be in [0,1]";

   function Checked (X : Real) return Real
   is (if F.Is_Finite (X) then X else raise Arithmetic_Failure);
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Sub (X, Y : Real) return Real
   is (Checked (X - Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));
   function Quot (X, Y : Real) return Real
   is (if Y = 0.0 then raise Arithmetic_Failure else Checked (X / Y));

   function Unit (V : Quat) return Quat;
   function Unit3 (V : Vec3) return Vec3;
   function Matrix_Of (U : Quat) return Mat3;
   function Axis_Angle (Axis : Vec3; Angle : Real) return Quat;
   function Vector_Of (U : Quat) return Vec3;
   function From_Vector (V : Vec3) return Quat;

   function Is_Finite (V : Quat) return Boolean
   is (for all X of V => F.Is_Finite (X));
   function Is_Finite (V : Vec3) return Boolean
   is (for all X of V => F.Is_Finite (X));

   function Unit (V : Quat) return Quat is
      Scale  : Real := 0.0;
      Square : Real := 0.0;
      R      : Quat;
   begin
      for X of V loop
         Scale := Real'Max (Scale, F.Abs_Value (X));
      end loop;
      for I in V'Range loop
         R (I) := Quot (V (I), Scale);
         Square := Add (Square, Mul (R (I), R (I)));
      end loop;
      Square := M.Sqrt (Square);
      for X of R loop
         X := Quot (X, Square);
      end loop;
      return R;
   end Unit;

   function Unit3 (V : Vec3) return Vec3 is
      Q : constant Quat := Unit ([0.0, V (1), V (2), V (3)]);
   begin
      return [Q (2), Q (3), Q (4)];
   end Unit3;

   function Zero (V : Quat) return Boolean
   is (for all X of V => X = 0.0);
   function Zero (V : Vec3) return Boolean
   is (for all X of V => X = 0.0);

   function Norm3 (V : Quat) return Real
   is (Checked
         (M.Sqrt
            (Add
               (Add (Mul (V (2), V (2)), Mul (V (3), V (3))),
                Mul (V (4), V (4))))));

   function Product (A, B : Quat) return Quat
   is ([Sub
          (Sub
             (Sub (Mul (A (1), B (1)), Mul (A (2), B (2))),
              Mul (A (3), B (3))),
           Mul (A (4), B (4))),
        Sub
          (Add
             (Add (Mul (A (1), B (2)), Mul (A (2), B (1))),
              Mul (A (3), B (4))),
           Mul (A (4), B (3))),
        Add
          (Add
             (Sub (Mul (A (1), B (3)), Mul (A (2), B (4))),
              Mul (A (3), B (1))),
           Mul (A (4), B (2))),
        Add
          (Sub
             (Add (Mul (A (1), B (4)), Mul (A (2), B (3))),
              Mul (A (3), B (2))),
           Mul (A (4), B (1)))]);

   function Conj (Q : Quat) return Quat
   is ([Q (1), -Q (2), -Q (3), -Q (4)]);

   function Matrix_Of (U : Quat) return Mat3 is
      W  : constant Real := U (1);
      X  : constant Real := U (2);
      Y  : constant Real := U (3);
      Z  : constant Real := U (4);
      XX : constant Real := Mul (X, X);
      YY : constant Real := Mul (Y, Y);
      ZZ : constant Real := Mul (Z, Z);
      XY : constant Real := Mul (X, Y);
      XZ : constant Real := Mul (X, Z);
      YZ : constant Real := Mul (Y, Z);
      WX : constant Real := Mul (W, X);
      WY : constant Real := Mul (W, Y);
      WZ : constant Real := Mul (W, Z);
   begin
      return
        [Sub (1.0, Mul (2.0, Add (YY, ZZ))),
         Mul (2.0, Sub (XY, WZ)),
         Mul (2.0, Add (XZ, WY)),
         Mul (2.0, Add (XY, WZ)),
         Sub (1.0, Mul (2.0, Add (XX, ZZ))),
         Mul (2.0, Sub (YZ, WX)),
         Mul (2.0, Sub (XZ, WY)),
         Mul (2.0, Add (YZ, WX)),
         Sub (1.0, Mul (2.0, Add (XX, YY)))];
   end Matrix_Of;

   function Axis_Angle (Axis : Vec3; Angle : Real) return Quat is
      U    : constant Vec3 := Unit3 (Axis);
      Half : constant Real := Mul (Angle, 0.5);
      S    : constant Real := M.Sin (Half);
   begin
      return [M.Cos (Half), Mul (U (1), S), Mul (U (2), S), Mul (U (3), S)];
   end Axis_Angle;

   function Bad_Q (Name : Text) return Quat_Result
   is (Item => [others => 0.0], Err => Invalid (Name, Bad_Finite'Access));
   function Bad_Zero_Q (Name : Text) return Quat_Result
   is (Item => [others => 0.0], Err => Invalid (Name, Bad_Zero'Access));
   function Overflow_Q return Quat_Result
   is (Item => [others => 0.0], Err => Overflow);

   function Check (Name : Text; V : Quat) return Error
   is (if not Is_Finite (V)
       then Invalid (Name, Bad_Finite'Access)
       elsif Zero (V)
       then Invalid (Name, Bad_Zero'Access)
       else (Kind => No_Error));

   function Rotation_To_Matrix (Q : Quat) return Mat_Result is
      E : constant Error := Check (Name_Q'Access, Q);
   begin
      if E.Kind /= No_Error then
         return (Item => [others => 0.0], Err => E);
      end if;
      return (Item => Matrix_Of (Unit (Q)), Err => (Kind => No_Error));
   exception
      when Arithmetic_Failure =>
         return (Item => [others => 0.0], Err => Overflow);
   end Rotation_To_Matrix;

   function Rotate (Q : Quat; V : Vec3) return Vec_Result is
      E : constant Error := Check (Name_Q'Access, Q);
      R : Vec3 := [others => 0.0];
   begin
      if E.Kind /= No_Error then
         return (Item => R, Err => E);
      elsif not Is_Finite (V) then
         return (Item => R, Err => Invalid (Name_V'Access, Bad_Finite'Access));
      end if;
      declare
         Mx : constant Mat3 := Matrix_Of (Unit (Q));
      begin
         for Row in 1 .. 3 loop
            for Col in 1 .. 3 loop
               R (Row) :=
                 Add (R (Row), Mul (Mx (3 * (Row - 1) + Col), V (Col)));
            end loop;
         end loop;
      end;
      return (Item => R, Err => (Kind => No_Error));
   exception
      when Arithmetic_Failure =>
         return (Item => [others => 0.0], Err => Overflow);
   end Rotate;

   function From_Axis_Angle (Axis : Vec3; Angle : Real) return Quat_Result is
   begin
      if not Is_Finite (Axis) then
         return Bad_Q (Name_Axis'Access);
      elsif Zero (Axis) then
         return Bad_Zero_Q (Name_Axis'Access);
      elsif not F.Is_Finite (Angle) then
         return Bad_Q (Name_Angle'Access);
      end if;
      return (Item => Axis_Angle (Axis, Angle), Err => (Kind => No_Error));
   exception
      when Arithmetic_Failure =>
         return Overflow_Q;
   end From_Axis_Angle;

   function Angle_Between (A, B : Quat) return Angle_Result is
      Ea : constant Error := Check (Name_A'Access, A);
      Eb : constant Error := Check (Name_B'Access, B);
   begin
      if Ea.Kind /= No_Error then
         return (Item => 0.0, Err => Ea);
      elsif Eb.Kind /= No_Error then
         return (Item => 0.0, Err => Eb);
      end if;
      declare
         R : constant Quat := Product (Conj (Unit (A)), Unit (B));
      begin
         return
           (Item => Mul (2.0, M.Arctan (Norm3 (R), F.Abs_Value (R (1)))),
            Err  => (Kind => No_Error));
      end;
   exception
      when Arithmetic_Failure =>
         return (Item => 0.0, Err => Overflow);
   end Angle_Between;

   --  The rotation vector of a unit quaternion (length at most pi).
   function Vector_Of (U : Quat) return Vec3 is
      Q : Quat := U;
      L : Real;
   begin
      if Q (1) < 0.0 then
         for X of Q loop
            X := -X;
         end loop;
      end if;
      L := Norm3 (Q);
      if L <= 0.0 then
         return [0.0, 0.0, 0.0];
      end if;
      declare
         Axis  : constant Vec3 := Unit3 ([Q (2), Q (3), Q (4)]);
         Angle : constant Real := Mul (2.0, M.Arctan (L, Q (1)));
      begin
         return
           [Mul (Axis (1), Angle),
            Mul (Axis (2), Angle),
            Mul (Axis (3), Angle)];
      end;
   end Vector_Of;

   function From_Vector (V : Vec3) return Quat is
      Len : constant Real :=
        Checked
          (M.Sqrt
             (Add
                (Add (Mul (V (1), V (1)), Mul (V (2), V (2))),
                 Mul (V (3), V (3)))));
   begin
      if Len <= M.Sqrt (F.Epsilon) then
         return
           Unit ([1.0, Mul (V (1), 0.5), Mul (V (2), 0.5), Mul (V (3), 0.5)]);
      end if;
      return Axis_Angle (V, Len);
   end From_Vector;

   function Slerp (A, B : Quat; T : Real) return Quat_Result is
      Ea : constant Error := Check (Name_A'Access, A);
      Eb : constant Error := Check (Name_B'Access, B);
   begin
      if Ea.Kind /= No_Error then
         return (Item => [others => 0.0], Err => Ea);
      elsif Eb.Kind /= No_Error then
         return (Item => [others => 0.0], Err => Eb);
      elsif not F.Is_Finite (T) then
         return Bad_Q (Name_T'Access);
      elsif T < 0.0 or else T > 1.0 then
         return
           (Item => [others => 0.0],
            Err  => Invalid (Name_T'Access, Bad_Range'Access));
      end if;
      declare
         Ua  : constant Quat := Unit (A);
         Ub  : constant Quat := Unit (B);
         Vec : Vec3 := Vector_Of (Product (Conj (Ua), Ub));
      begin
         for X of Vec loop
            X := Mul (X, T);
         end loop;
         return
           (Item => Unit (Product (Ua, From_Vector (Vec))),
            Err  => (Kind => No_Error));
      end;
   exception
      when Arithmetic_Failure =>
         return Overflow_Q;
   end Slerp;

   Name_Ca : aliased constant String := "ca";
   Name_Cb : aliased constant String := "cb";
   Name_Cq : aliased constant String := "covariance_q";
   Bad_Psd : aliased constant String := "must be positive semidefinite";
   Bad_Sym : aliased constant String := "must be symmetric";

   function Check_Cov (Name : Text; C : Mat3) return Error;
   function Propagate (J, C : Mat3) return Mat3;

   --  Finite, symmetric and positive semidefinite within 128 epsilon after
   --  scaling by the largest entry (a scaled Cholesky factor).
   function Check_Cov (Name : Text; C : Mat3) return Error is
      Scale : Real := 0.0;
      A     : Mat3 := [others => 0.0];
      L     : Mat3 := [others => 0.0];
      Tol   : constant Real := 128.0 * Real'Model_Epsilon;
   begin
      for X of C loop
         if not F.Is_Finite (X) then
            return Invalid (Name, Bad_Finite'Access);
         end if;
         Scale := Real'Max (Scale, F.Abs_Value (X));
      end loop;
      if Scale <= 0.0 then
         return (Kind => No_Error);
      end if;
      for I in C'Range loop
         A (I) := Quot (C (I), Scale);
      end loop;
      for I in 1 .. 3 loop
         if A (3 * (I - 1) + I) < 0.0 then
            return Invalid (Name, Bad_Psd'Access);
         end if;
         for J in 1 .. I - 1 loop
            if F.Abs_Value (Sub (A (3 * (I - 1) + J), A (3 * (J - 1) + I)))
              > Tol
            then
               return Invalid (Name, Bad_Sym'Access);
            end if;
         end loop;
      end loop;
      for I in 1 .. 3 loop
         for J in 1 .. I loop
            declare
               Residual : Real := A (3 * (I - 1) + J);
               Pivot    : Real;
               Value    : Real := 0.0;
            begin
               for K in 1 .. J - 1 loop
                  Residual :=
                    Sub
                      (Residual,
                       Mul (L (3 * (I - 1) + K), L (3 * (J - 1) + K)));
               end loop;
               Pivot := L (3 * (J - 1) + J);
               if I = J then
                  if Residual < -Tol then
                     return Invalid (Name, Bad_Psd'Access);
                  elsif Residual > 0.0 then
                     Value := M.Sqrt (Residual);
                  end if;
               elsif Pivot > 0.0 then
                  Value := Quot (Residual, Pivot);
               elsif F.Abs_Value (Residual) > Tol then
                  return Invalid (Name, Bad_Psd'Access);
               end if;
               L (3 * (I - 1) + J) := Value;
            end;
         end loop;
      end loop;
      return (Kind => No_Error);
   exception
      when Arithmetic_Failure =>
         return Overflow;
   end Check_Cov;

   --  J C J^T for row-major 3 by 3 matrices.
   function Propagate (J, C : Mat3) return Mat3 is
      R : Mat3 := [others => 0.0];
   begin
      for I in 1 .. 3 loop
         for N in 1 .. 3 loop
            for K in 1 .. 3 loop
               for L in 1 .. 3 loop
                  R (3 * (I - 1) + N) :=
                    Add
                      (R (3 * (I - 1) + N),
                       Mul
                         (Mul (J (3 * (I - 1) + K), C (3 * (K - 1) + L)),
                          J (3 * (N - 1) + L)));
               end loop;
            end loop;
         end loop;
      end loop;
      return R;
   end Propagate;

   function Compose_U
     (A : Quat; CA : Mat3; B : Quat; CB : Mat3) return Quat_Cov_Result
   is
      Ea  : constant Error := Check (Name_A'Access, A);
      Eca : constant Error := Check_Cov (Name_Ca'Access, CA);
      Eb  : constant Error := Check (Name_B'Access, B);
      Ecb : constant Error := Check_Cov (Name_Cb'Access, CB);
      Bad : constant Error :=
        (if Ea.Kind /= No_Error
         then Ea
         elsif Eca.Kind /= No_Error
         then Eca
         elsif Eb.Kind /= No_Error
         then Eb
         else Ecb);
   begin
      if Bad.Kind /= No_Error then
         return (Err => Bad, others => <>);
      end if;
      declare
         Ua    : constant Quat := Unit (A);
         Moved : constant Mat3 := Propagate (Matrix_Of (Ua), CB);
         Cov   : Mat3;
      begin
         for I in Cov'Range loop
            Cov (I) := Add (CA (I), Moved (I));
         end loop;
         return
           (Item => Unit (Unit (Product (Ua, Unit (B)))),
            Cov  => Cov,
            Err  => (Kind => No_Error));
      end;
   exception
      when Arithmetic_Failure =>
         return (Err => Overflow, others => <>);
   end Compose_U;

   function Inverse_Rotation_U (Q : Quat; CQ : Mat3) return Quat_Cov_Result is
      Eq  : constant Error := Check (Name_Q'Access, Q);
      Ec  : constant Error := Check_Cov (Name_Cq'Access, CQ);
      Bad : constant Error := (if Eq.Kind /= No_Error then Eq else Ec);
   begin
      if Bad.Kind /= No_Error then
         return (Err => Bad, others => <>);
      end if;
      declare
         Inv : constant Quat := Conj (Unit (Q));
      begin
         return
           (Item => Inv,
            Cov  => Propagate (Matrix_Of (Inv), CQ),
            Err  => (Kind => No_Error));
      end;
   exception
      when Arithmetic_Failure =>
         return (Err => Overflow, others => <>);
   end Inverse_Rotation_U;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   use Math;

   type Wide_Array is array (Natural range <>) of Long_Float;
   subtype W3 is Wide_Array (0 .. 2);
   subtype W4 is Wide_Array (0 .. 3);
   subtype W9 is Wide_Array (0 .. 8);
   subtype W16 is Wide_Array (0 .. 15);

   Name_Matrix      : aliased constant String := "matrix";
   Name_Vector      : aliased constant String := "vector";
   Name_Angles      : aliased constant String := "angles";
   Name_Quaternions : aliased constant String := "quaternions";
   Name_Weights     : aliased constant String := "weights";
   Name_Mean        : aliased constant String := "mean";
   Zero_Length      : aliased constant String := "must have nonzero length";
   Not_Finite       : aliased constant String := "the result is not finite";
   Not_Rotation     : aliased constant String := "must be a proper rotation";
   Not_Det_One      : aliased constant String := "must have determinant one";
   Bad_Count        : aliased constant String :=
     "one weight per quaternion, nonempty";
   Negative         : aliased constant String := "must be nonnegative";
   No_Sum           : aliased constant String := "must have positive sum";
   Vector_Length    : aliased constant String :=
     "the vector length is not representable";

   Machine_Eps : constant Long_Float := Long_Float (F.Epsilon);
   Eps_64      : constant Long_Float := 2.220446049250313e-16;

   function Hypot (A, B : Long_Float) return Long_Float;
   procedure Check_Finite (Name : Text; A : Wide_Array; Err : in out Error);
   procedure Check_Out (A : Wide_Array; Err : in out Error);
   procedure Unit
     (Name : Text; A : Wide_Array; R : out Wide_Array; Err : in out Error);
   function To_Matrix (Q : W4) return W9;
   procedure From_Axis_Angle
     (Axis : W3; Angle : Long_Float; Q : out W4; Err : in out Error);
   procedure From_Vector (V : W3; Q : out W4; Err : in out Error);
   procedure To_Axis_Angle_Wide
     (Q_In : W4; Axis : out W3; Angle : out Long_Float; Err : in out Error);
   procedure Jacobi (Mat, Vec : in out W16; P, Q : Natural);

   function Finite (X : Long_Float) return Boolean
   is (Ricemath_Algebras.Long_Float_Types.Is_Finite (X));

   function All_Finite (A : Wide_Array) return Boolean
   is (for all X of A => Finite (X));

   function Hypot (A, B : Long_Float) return Long_Float is
      M : constant Long_Float := Long_Float'Max (abs A, abs B);
   begin
      if M = 0.0 then
         return 0.0;
      end if;
      return M * Sqrt ((A / M)**2 + (B / M)**2);
   end Hypot;

   function Norm3 (V : W3) return Long_Float
   is (Hypot (Hypot (V (0), V (1)), V (2)));

   procedure Check_Finite (Name : Text; A : Wide_Array; Err : in out Error) is
   begin
      if not All_Finite (A) then
         Err := Invalid (Name, Bad_Finite'Access);
      end if;
   end Check_Finite;

   procedure Check_Out (A : Wide_Array; Err : in out Error) is
   begin
      if Err.Kind = No_Error and then not All_Finite (A) then
         Err := No_Value_Error (Not_Finite'Access);
      end if;
   end Check_Out;

   --  R is A scaled to length one. R and A have the same range.
   procedure Unit
     (Name : Text; A : Wide_Array; R : out Wide_Array; Err : in out Error)
   is
      Scale  : Long_Float := 0.0;
      Square : Long_Float := 0.0;
      Length : Long_Float;
   begin
      R := [others => 0.0];
      Check_Finite (Name, A, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      for X of A loop
         Scale := Long_Float'Max (Scale, abs X);
      end loop;
      if Scale <= 0.0 then
         Err := Invalid (Name, Zero_Length'Access);
         return;
      end if;
      for I in A'Range loop
         R (I) := A (I) / Scale;
         Square := Square + R (I) * R (I);
      end loop;
      Length := Sqrt (Square);
      for I in R'Range loop
         R (I) := R (I) / Length;
      end loop;
      Check_Out (R, Err);
   end Unit;

   function To_Matrix (Q : W4) return W9 is
      W : constant Long_Float := Q (0);
      X : constant Long_Float := Q (1);
      Y : constant Long_Float := Q (2);
      Z : constant Long_Float := Q (3);
   begin
      return
        [1.0 - 2.0 * (Y * Y + Z * Z),
         2.0 * (X * Y - W * Z),
         2.0 * (X * Z + W * Y),
         2.0 * (X * Y + W * Z),
         1.0 - 2.0 * (X * X + Z * Z),
         2.0 * (Y * Z - W * X),
         2.0 * (X * Z - W * Y),
         2.0 * (Y * Z + W * X),
         1.0 - 2.0 * (X * X + Y * Y)];
   end To_Matrix;

   function Product (A, B : W4) return W4
   is ([A (0) * B (0) - A (1) * B (1) - A (2) * B (2) - A (3) * B (3),
        A (0) * B (1) + A (1) * B (0) + A (2) * B (3) - A (3) * B (2),
        A (0) * B (2) - A (1) * B (3) + A (2) * B (0) + A (3) * B (1),
        A (0) * B (3) + A (1) * B (2) - A (2) * B (1) + A (3) * B (0)]);

   function To_Quad (A : W4) return Quad
   is ([Real (A (0)), Real (A (1)), Real (A (2)), Real (A (3))]);

   function To_Vec3 (A : W3) return Vec3
   is ([Real (A (0)), Real (A (1)), Real (A (2))]);

   function Widen (Q : Quad) return W4
   is ([Long_Float (Q (1)),
        Long_Float (Q (2)),
        Long_Float (Q (3)),
        Long_Float (Q (4))]);

   function Widen (V : Vec3) return W3
   is ([Long_Float (V (1)), Long_Float (V (2)), Long_Float (V (3))]);

   procedure From_Axis_Angle
     (Axis : W3; Angle : Long_Float; Q : out W4; Err : in out Error)
   is
      U : W3;
      H : constant Long_Float := Angle / 2.0;
      S : constant Long_Float := Sin (H);
   begin
      Q := [others => 0.0];
      if not Finite (Angle) then
         Err := Invalid (Name_Angle'Access, Bad_Finite'Access);
         return;
      end if;
      Unit (Name_Axis'Access, Axis, U, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      Unit
        (Name_Axis'Access, [Cos (H), U (0) * S, U (1) * S, U (2) * S], Q, Err);
   end From_Axis_Angle;

   procedure From_Vector (V : W3; Q : out W4; Err : in out Error) is
      Angle : Long_Float;
   begin
      Q := [others => 0.0];
      Check_Finite (Name_Vector'Access, V, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      Angle := Norm3 (V);
      if not Finite (Angle) then
         Err := No_Value_Error (Vector_Length'Access);
         return;
      end if;
      if Angle <= Sqrt (Eps_64) then
         Unit
           (Name_Vector'Access,
            [1.0, V (0) / 2.0, V (1) / 2.0, V (2) / 2.0],
            Q,
            Err);
      else
         From_Axis_Angle (V, Angle, Q, Err);
      end if;
   end From_Vector;

   procedure To_Axis_Angle_Wide
     (Q_In : W4; Axis : out W3; Angle : out Long_Float; Err : in out Error)
   is
      Q      : W4;
      Vec    : W3;
      Length : Long_Float;
   begin
      Axis := [1.0, 0.0, 0.0];
      Angle := 0.0;
      Unit (Name_Q'Access, Q_In, Q, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      if Q (0) < 0.0 then
         Q := [-Q (0), -Q (1), -Q (2), -Q (3)];
      end if;
      Vec := [Q (1), Q (2), Q (3)];
      Length := Norm3 (Vec);
      if Length <= 0.0 then
         return;
      end if;
      Unit (Name_Q'Access, Vec, Axis, Err);
      Angle := 2.0 * Arctan (Length, Q (0));
   end To_Axis_Angle_Wide;

   function Rotation_From_Matrix (Matrix : Mat9) return Quad_Result is
      M                                  : W9;
      Err                                : Error;
      Tol                                : constant Long_Float :=
        128.0 * Machine_Eps;
      Dot                                : Long_Float;
      Target                             : Long_Float;
      A, B, C, D, E, Fv, G, H, I, Det, S : Long_Float;
      Cand                               : W4;
      Largest                            : Natural := 0;
      Q, U                               : W4;
   begin
      for K in M'Range loop
         M (K) := Long_Float (Matrix (K + 1));
      end loop;
      Check_Finite (Name_Matrix'Access, M, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      for R in 0 .. 2 loop
         for Col in 0 .. 2 loop
            Dot := 0.0;
            for K in 0 .. 2 loop
               Dot := Dot + M (R * 3 + K) * M (Col * 3 + K);
            end loop;
            Target := (if R = Col then 1.0 else 0.0);
            if abs (Dot - Target) > Tol then
               return
                 (Err    => Invalid (Name_Matrix'Access, Not_Rotation'Access),
                  others => <>);
            end if;
         end loop;
      end loop;
      A := M (0);
      B := M (1);
      C := M (2);
      D := M (3);
      E := M (4);
      Fv := M (5);
      G := M (6);
      H := M (7);
      I := M (8);
      Det := A * (E * I - Fv * H) - B * (D * I - Fv * G) + C * (D * H - E * G);
      if abs (Det - 1.0) > Tol then
         return
           (Err    => Invalid (Name_Matrix'Access, Not_Det_One'Access),
            others => <>);
      end if;
      Cand :=
        [1.0 + A + E + I, 1.0 + A - E - I, 1.0 - A + E - I, 1.0 - A - E + I];
      for K in 1 .. 3 loop
         if Cand (K) > Cand (Largest) then
            Largest := K;
         end if;
      end loop;
      S := 2.0 * Sqrt (Cand (Largest));
      case Largest is
         when 0      =>
            Q := [S * 0.25, (H - Fv) / S, (C - G) / S, (D - B) / S];

         when 1      =>
            Q := [(H - Fv) / S, S * 0.25, (B + D) / S, (C + G) / S];

         when 2      =>
            Q := [(C - G) / S, (B + D) / S, S * 0.25, (Fv + H) / S];

         when others =>
            Q := [(D - B) / S, (C + G) / S, (Fv + H) / S, S * 0.25];
      end case;
      Unit (Name_Matrix'Access, Q, U, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      return (Item => To_Quad (U), Err => Err);
   end Rotation_From_Matrix;

   function To_Axis_Angle (Q : Quad) return Axis_Angle_Result is
      Axis  : W3;
      Angle : Long_Float;
      Err   : Error;
   begin
      To_Axis_Angle_Wide (Widen (Q), Axis, Angle, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      return (Axis => To_Vec3 (Axis), Angle => Real (Angle), Err => Err);
   end To_Axis_Angle;

   function From_Rotation_Vector (Vector : Vec3) return Quad_Result is
      Q   : W4;
      Err : Error;
   begin
      From_Vector (Widen (Vector), Q, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      return (Item => To_Quad (Q), Err => Err);
   end From_Rotation_Vector;

   function To_Rotation_Vector (Q : Quad) return Vec3_Result is
      Axis  : W3;
      Angle : Long_Float;
      Err   : Error;
      Out_V : W3;
   begin
      To_Axis_Angle_Wide (Widen (Q), Axis, Angle, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      Out_V := [Axis (0) * Angle, Axis (1) * Angle, Axis (2) * Angle];
      Check_Out (Out_V, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      return (Item => To_Vec3 (Out_V), Err => Err);
   end To_Rotation_Vector;

   type Axes is record
      I, J, K  : Natural;
      Odd      : Boolean;
      Repeated : Boolean;
   end record;

   function Axes_Of (O : Euler_Order) return Axes
   is (case O is
         when XYZ => (0, 1, 2, False, False),
         when XZY => (0, 2, 1, True, False),
         when YXZ => (1, 0, 2, True, False),
         when YZX => (1, 2, 0, False, False),
         when ZXY => (2, 0, 1, False, False),
         when ZYX => (2, 1, 0, True, False),
         when XYX => (0, 1, 2, False, True),
         when XZX => (0, 2, 1, True, True),
         when YXY => (1, 0, 2, True, True),
         when YZY => (1, 2, 0, False, True),
         when ZXZ => (2, 0, 1, False, True),
         when ZYZ => (2, 1, 0, True, True));

   function From_Euler (Angles : Vec3; Order : Euler_Order) return Quad_Result
   is
      A    : constant W3 := Widen (Angles);
      Ax   : constant Axes := Axes_Of (Order);
      Last : constant Natural := (if Ax.Repeated then Ax.I else Ax.K);
      Seq  : constant array (0 .. 2) of Natural := [Ax.I, Ax.J, Last];
      Q    : W4 := [1.0, 0.0, 0.0, 0.0];
      U, R : W4;
      V    : W3;
      Err  : Error;
   begin
      Check_Finite (Name_Angles'Access, A, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      for N in 0 .. 2 loop
         V := [others => 0.0];
         V (Seq (N)) := 1.0;
         From_Axis_Angle (V, A (N), R, Err);
         if Err.Kind /= No_Error then
            return (Err => Err, others => <>);
         end if;
         Q := Product (R, Q);
      end loop;
      Unit (Name_Angles'Access, Q, U, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      return (Item => To_Quad (U), Err => Err);
   end From_Euler;

   function To_Euler (Q : Quad; Order : Euler_Order) return Euler_Result is
      U       : W4;
      Err     : Error;
      Ax      : constant Axes := Axes_Of (Order);
      Mat     : W9;
      Measure : Long_Float;
      Lock    : Boolean;
      A, B, C : Long_Float := 0.0;

      function M (R, Col : Natural) return Long_Float
      is (Mat (R * 3 + Col));
   begin
      Unit (Name_Q'Access, Widen (Q), U, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      Mat := To_Matrix (U);
      declare
         I : Natural renames Ax.I;
         J : Natural renames Ax.J;
         K : Natural renames Ax.K;
      begin
         if Ax.Repeated then
            Measure := Hypot (M (I, J), M (I, K));
         else
            Measure := Hypot (M (I, I), M (J, I));
         end if;
         Lock := Measure <= 16.0 * Machine_Eps;
         if Ax.Repeated then
            B := Arctan (Measure, M (I, I));
            if Lock then
               A := Arctan (-M (J, K), M (J, J));
            else
               A := Arctan (M (I, J), M (I, K));
               C := Arctan (M (J, I), -M (K, I));
            end if;
         else
            B := Arctan (-M (K, I), Measure);
            if Lock then
               A := Arctan (-M (J, K), M (J, J));
            else
               A := Arctan (M (K, J), M (K, K));
               C := Arctan (M (J, I), M (I, I));
            end if;
         end if;
      end;
      if Ax.Odd then
         A := -A;
         B := -B;
         C := -C;
      end if;
      declare
         Out_V : constant W3 := [A, B, C];
      begin
         Check_Out (Out_V, Err);
         if Err.Kind /= No_Error then
            return (Err => Err, others => <>);
         end if;
         return (Angles => To_Vec3 (Out_V), Locked => Lock, Err => Err);
      end;
   end To_Euler;

   procedure Jacobi (Mat, Vec : in out W16; P, Q : Natural) is
      Off        : constant Long_Float := Mat (P * 4 + Q);
      Angle      : Long_Float;
      C, S, X, Y : Long_Float;
   begin
      if abs Off <= Eps_64 then
         return;
      end if;
      Angle := 0.5 * Arctan (2.0 * Off, Mat (Q * 4 + Q) - Mat (P * 4 + P));
      C := Cos (Angle);
      S := Sin (Angle);
      for K in 0 .. 3 loop
         X := Mat (K * 4 + P);
         Y := Mat (K * 4 + Q);
         Mat (K * 4 + P) := C * X - S * Y;
         Mat (K * 4 + Q) := S * X + C * Y;
         X := Vec (K * 4 + P);
         Y := Vec (K * 4 + Q);
         Vec (K * 4 + P) := C * X - S * Y;
         Vec (K * 4 + Q) := S * X + C * Y;
      end loop;
      for K in 0 .. 3 loop
         X := Mat (P * 4 + K);
         Y := Mat (Q * 4 + K);
         Mat (P * 4 + K) := C * X - S * Y;
         Mat (Q * 4 + K) := S * X + C * Y;
      end loop;
      Mat (P * 4 + Q) := 0.0;
      Mat (Q * 4 + P) := 0.0;
   end Jacobi;

   function Mean_Rotation
     (Quaternions : Quad_Array; Weights : Real_Array) return Quad_Result
   is
      N       : constant Natural := Quaternions'Length;
      W       : Wide_Array (0 .. Natural'Max (N, 1) - 1) := [others => 0.0];
      Scale   : Long_Float := 0.0;
      Total   : Long_Float := 0.0;
      Mat     : W16 := [others => 0.0];
      Vec     : W16 := [others => 0.0];
      Err     : Error;
      Q, U    : W4;
      Wn      : Long_Float;
      Largest : Natural := 0;
   begin
      if N = 0 or else N /= Weights'Length then
         return
           (Err    => Invalid (Name_Weights'Access, Bad_Count'Access),
            others => <>);
      end if;
      for K in 0 .. N - 1 loop
         W (K) := Long_Float (Weights (Weights'First + K));
      end loop;
      Check_Finite (Name_Weights'Access, W, Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      for X of W loop
         if X < 0.0 then
            return
              (Err    => Invalid (Name_Weights'Access, Negative'Access),
               others => <>);
         end if;
         Scale := Long_Float'Max (Scale, X);
      end loop;
      if Scale <= 0.0 then
         return
           (Err => Invalid (Name_Weights'Access, No_Sum'Access), others => <>);
      end if;
      for X of W loop
         Total := Total + X / Scale;
      end loop;
      for K in 0 .. N - 1 loop
         Unit
           (Name_Quaternions'Access,
            Widen (Quaternions (Quaternions'First + K)),
            Q,
            Err);
         if Err.Kind /= No_Error then
            return (Err => Err, others => <>);
         end if;
         Wn := W (K) / Scale / Total;
         for I in 0 .. 3 loop
            for J in 0 .. 3 loop
               Mat (I * 4 + J) := Mat (I * 4 + J) + Wn * (Q (I) * Q (J));
            end loop;
         end loop;
      end loop;
      for I in 0 .. 3 loop
         Vec (I * 4 + I) := 1.0;
      end loop;
      for Sweep in 1 .. 32 loop
         for P in 0 .. 3 loop
            for R in P + 1 .. 3 loop
               Jacobi (Mat, Vec, P, R);
            end loop;
         end loop;
      end loop;
      for I in 1 .. 3 loop
         if Mat (I * 4 + I) > Mat (Largest * 4 + Largest) then
            Largest := I;
         end if;
      end loop;
      Unit
        (Name_Mean'Access,
         [Vec (Largest),
          Vec (4 + Largest),
          Vec (8 + Largest),
          Vec (12 + Largest)],
         U,
         Err);
      if Err.Kind /= No_Error then
         return (Err => Err, others => <>);
      end if;
      return (Item => To_Quad (U), Err => Err);
   end Mean_Rotation;
end Ricemath_Algebras.Rotation;
