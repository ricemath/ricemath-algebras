with AUnit.Assertions;
with Ricemath_Algebras.Division;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Uncertain_Division;

package body Uncertain_Division_Tests is
   use type Ricemath_Algebras.Errors.Error_Kind;
   package Er renames Ricemath_Algebras.Errors;
   package D is new Ricemath_Algebras.Division (Long_Float);
   package U is new Ricemath_Algebras.Uncertain_Division (Long_Float);
   use type U.Element;

   Sig   : constant Ricemath_Algebras.Signatures.Signature :=
     Ricemath_Algebras.Signatures.Quaternion;
   Sigma : constant Long_Float := 1.0e-3;

   --  The inputs of tests/uncertainty.rs and go/uncertainty_test.go.
   A : constant U.Element := [1.2, -0.7, 0.4, 0.9];
   B : constant U.Element := [0.5, 1.1, -0.8, 0.3];

   function Diagonal return U.Element;
   function Diagonal return U.Element is
      C : U.Element (0 .. 15) := [others => 0.0];
   begin
      for I in 0 .. 3 loop
         C (I * 4 + I) := Sigma * Sigma;
      end loop;
      return C;
   end Diagonal;

   --  Central differences of the plain quotient: a route that shares no
   --  code with the analytic Jacobian.
   function Numeric_Cov (Right : Boolean) return U.Element;
   function Numeric_Cov (Right : Boolean) return U.Element is
      H              : constant Long_Float := 1.0e-6;
      Cov            : U.Element (0 .. 15) := [others => 0.0];
      Plus, Minus, Q : D.Element (0 .. 3);
      E              : Er.Error;
      Jac            : array (0 .. 3, 0 .. 3) of Long_Float;
   begin
      for Which in 0 .. 1 loop
         for K in 0 .. 3 loop
            for Side in 0 .. 1 loop
               declare
                  X    : U.Element := A;
                  Y    : U.Element := B;
                  Step : constant Long_Float := (if Side = 0 then H else -H);
               begin
                  if Which = 0 then
                     X (K) := X (K) + Step;
                  else
                     Y (K) := Y (K) + Step;
                  end if;
                  Q := [others => 0.0];
                  if Right then
                     D.Div_Right (Sig, D.Element (X), D.Element (Y), Q, E);
                  else
                     D.Div_Left (Sig, D.Element (X), D.Element (Y), Q, E);
                  end if;
                  AUnit.Assertions.Assert
                    (E.Kind = Er.No_Error, "plain quotient");
                  if Side = 0 then
                     Plus := Q;
                  else
                     Minus := Q;
                  end if;
               end;
            end loop;
            for I in 0 .. 3 loop
               Jac (K, I) := (Plus (I) - Minus (I)) / (2.0 * H);
            end loop;
         end loop;
         for I in 0 .. 3 loop
            for J in 0 .. 3 loop
               for K in 0 .. 3 loop
                  Cov (I * 4 + J) :=
                    Cov (I * 4 + J) + Sigma * Sigma * Jac (K, I) * Jac (K, J);
               end loop;
            end loop;
         end loop;
      end loop;
      return Cov;
   end Numeric_Cov;

   procedure Close (Got, Want : U.Element; Name : String);
   procedure Close (Got, Want : U.Element; Name : String) is
   begin
      for I in Want'Range loop
         AUnit.Assertions.Assert
           (abs (Got (Got'First + I - Want'First) - Want (I))
            <= 1.0e-4 * Sigma * Sigma + 1.0e-6 * abs Want (I),
            Name & ": cov" & Integer'Image (I));
      end loop;
   end Close;

   procedure Check_Quotients (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Quotients (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O, Cov : U.Element (0 .. 15) := [others => 0.0];
      Plain  : D.Element (0 .. 3) := [others => 0.0];
      E      : Er.Error;
   begin
      --  Given a quaternion pair and the same standard deviation, when the
      --  quotient with a covariance runs, then the value is the plain
      --  quotient and the covariance is the finite-difference covariance.
      U.Div_Right_U (Sig, A, Diagonal, B, Diagonal, O (0 .. 3), Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.No_Error, "div_right_u");
      D.Div_Right (Sig, D.Element (A), D.Element (B), Plain, E);
      AUnit.Assertions.Assert (O (0 .. 3) = U.Element (Plain), "right value");
      Close (Cov, Numeric_Cov (True), "div_right_u");
      O := [others => 0.0];
      U.Div_Left_U (Sig, A, Diagonal, B, Diagonal, O (0 .. 3), Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.No_Error, "div_left_u");
      D.Div_Left (Sig, D.Element (A), D.Element (B), Plain, E);
      AUnit.Assertions.Assert (O (0 .. 3) = U.Element (Plain), "left value");
      Close (Cov, Numeric_Cov (False), "div_left_u");
   end Check_Quotients;

   procedure Check_Evaluate (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Evaluate (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inputs : constant U.Element := A & B;
      Covs   : constant U.Element := Diagonal & Diagonal;
      O      : U.Element (0 .. 3) := [others => 0.0];
      Cov    : U.Element (0 .. 15) := [others => 0.0];
      E      : Er.Error;
   begin
      --  Given the steps a b inverse multiply, when evaluated, then the
      --  value and covariance are those of div_right_u.
      U.Evaluate_U
        (Sig, [0, 1, U.Step_Inv, U.Step_Mul], Inputs, Covs, 2, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.No_Error, "evaluate_u");
      Close (Cov, Numeric_Cov (True), "evaluate_u");
      --  Given a b multiply and a again, an input used twice is one
      --  variable: a a conj multiply has the covariance of the norm.
      U.Evaluate_U
        (Sig, [0, 0, U.Step_Conj, U.Step_Mul], A & B, Covs, 2, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.No_Error, "evaluate_u twice");
      AUnit.Assertions.Assert (abs (O (1)) < 1.0e-12, "a conj a is real");
      AUnit.Assertions.Assert (Cov (0) > 0.0, "norm variance");
   end Check_Evaluate;

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O    : U.Element (0 .. 3) := [others => 0.0];
      Cov  : U.Element (0 .. 15) := [others => 0.0];
      Bad  : U.Element := Diagonal;
      Zero : constant U.Element (0 .. 3) := [others => 0.0];
      E    : Er.Error;
   begin
      --  Given a negative variance, a zero divisor, a bad step list or a
      --  short element, then the error is Invalid_Input or No_Value.
      Bad (0) := -1.0;
      U.Div_Right_U (Sig, A, Bad, B, Diagonal, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "negative variance");
      U.Div_Left_U (Sig, A, Diagonal, Zero, Diagonal, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.No_Value, "zero divisor");
      U.Div_Right_U (Sig, A (0 .. 2), Diagonal, B, Diagonal, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "short a");
      U.Evaluate_U (Sig, [0, U.Step_Mul], A, Diagonal, 1, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "stack");
      U.Evaluate_U (Sig, [1], A, Diagonal, 1, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "range");
      U.Evaluate_U (Sig, [0, 0], A, Diagonal, 1, O, Cov, E);
      AUnit.Assertions.Assert (E.Kind = Er.Invalid_Input, "two left");
   end Check_Invalid;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Quotients'Access, "quotient covariance");
      Register_Routine (T, Check_Evaluate'Access, "evaluate covariance");
      Register_Routine (T, Check_Invalid'Access, "uncertain invalid input");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain division");
   end Name;
end Uncertain_Division_Tests;
