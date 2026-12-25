with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Algebras.Long_Float_Types;
with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Rotation is
   package F is new Ricemath_Algebras.Real_Types (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   use Math;

   type Wide_Array is array (Natural range <>) of Long_Float;
   subtype W3 is Wide_Array (0 .. 2);
   subtype W4 is Wide_Array (0 .. 3);
   subtype W9 is Wide_Array (0 .. 8);
   subtype W16 is Wide_Array (0 .. 15);

   Name_Matrix      : aliased constant String := "matrix";
   Name_Q           : aliased constant String := "q";
   Name_Vector      : aliased constant String := "vector";
   Name_Angle       : aliased constant String := "angle";
   Name_Angles      : aliased constant String := "angles";
   Name_Axis        : aliased constant String := "axis";
   Name_Quaternions : aliased constant String := "quaternions";
   Name_Weights     : aliased constant String := "weights";
   Name_Mean        : aliased constant String := "mean";
   Bad_Finite       : aliased constant String := "must be finite";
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
