with Ada.Numerics.Generic_Elementary_Functions;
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
end Ricemath_Algebras.Rotation;
