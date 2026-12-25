with AUnit.Assertions;            use AUnit.Assertions;
with Ricemath_Algebras.Errors;    use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Interval;
with Ricemath_Algebras.Cd;

package body Interval_Tests is
   package I64 is new Ricemath_Algebras.Interval (Long_Float);
   package C64 is new Ricemath_Algebras.Cd (Long_Float);
   use I64;

   function Holds (V : Bounds; X : Long_Float) return Boolean
   is (V.Lo <= X and then X <= V.Hi);

   procedure Check_Mul (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Mul (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given quaternion intervals, when multiplied, then each product of
      --  sample elements lies in the result.
      A   : constant Bounds_Array (0 .. 3) :=
        [(1.0, 1.5), (-2.0, -1.0), (0.5, 0.5), (-0.25, 0.25)];
      B   : constant Bounds_Array (0 .. 3) :=
        [(0.5, 1.0), (0.0, 1.0), (-1.0, 1.0), (2.0, 3.0)];
      Out_I : Bounds_Array (0 .. 3);
      E     : Error;
   begin
      I64.Interval_Mul (Quaternion, A, B, Out_I, E);
      Assert (E.Kind = No_Error, "interval_mul error");
      for Step in 0 .. 2 loop
         declare
            Pick : constant Long_Float := Long_Float (Step) / 2.0;
            X, Y, Z : C64.Element (0 .. 3);
         begin
            for I in 0 .. 3 loop
               X (I) := A (I).Lo + Pick * (A (I).Hi - A (I).Lo);
               Y (I) := B (I).Lo + Pick * (B (I).Hi - B (I).Lo);
            end loop;
            C64.Mul (Quaternion, X, Y, Z, E);
            Assert (E.Kind = No_Error, "mul error");
            for I in 0 .. 3 loop
               Assert (Holds (Out_I (I), Z (I)), "product outside interval");
            end loop;
         end;
      end loop;
      --  Given exact points, then the result is the exact point product.
      I64.Interval_Mul
        (Quaternion,
         [(0.0, 0.0), (1.0, 1.0), (0.0, 0.0), (0.0, 0.0)],
         [(0.0, 0.0), (0.0, 0.0), (1.0, 1.0), (0.0, 0.0)],
         Out_I,
         E);
      Assert
        (E.Kind = No_Error and then Out_I (3) = (1.0, 1.0), "i j is not k");
   end Check_Mul;

   procedure Check_Norm (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Norm (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given the interval [-2, 1] and 3, when the norm is taken, then it
      --  holds 9 .. 13 and is not wider than 0.1 at each end.
      N : Bounds;
      E : Error;
   begin
      I64.Interval_Norm (Complex, [(-2.0, 1.0), (3.0, 3.0)], N, E);
      Assert (E.Kind = No_Error, "norm error");
      Assert (N.Lo <= 9.0 and then N.Lo >= 8.9, "norm low end");
      Assert (N.Hi >= 13.0 and then N.Hi <= 13.1, "norm high end");
   end Check_Norm;

   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given a wrong length, an inverted interval or an overflow, when
      --  called, then the error is of the kind of the folder.
      Ok    : constant Bounds_Array (0 .. 1) := [(0.0, 1.0), (0.0, 1.0)];
      Out_I : Bounds_Array (0 .. 1);
      N     : Bounds;
      E     : Error;
      Huge  : Long_Float := Long_Float'Last;
      Big   : constant Bounds_Array (0 .. 1) :=
        [(1.0E200, 1.0E200), (1.0E200, 1.0E200)];
   begin
      I64.Interval_Mul (Complex, Ok (0 .. 0), Ok, Out_I, E);
      Assert (E.Kind = Invalid_Input, "length");
      I64.Interval_Mul
        (Complex, Ok, [(2.0, 1.0), (0.0, 1.0)], Out_I, E);
      Assert (E.Kind = Invalid_Input, "inverted");
      Huge := Huge * 2.0;
      I64.Interval_Norm
        (Complex, [(0.0, Huge), (0.0, 1.0)], N, E);
      Assert (E.Kind = Invalid_Input, "not finite");
      I64.Interval_Norm (Complex, Big, N, E);
      Assert (E.Kind = No_Value, "overflow");
   end Check_Errors;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Mul'Access, "interval mul");
      Register_Routine (T, Check_Norm'Access, "interval norm");
      Register_Routine (T, Check_Errors'Access, "interval errors");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Interval"));
end Interval_Tests;
