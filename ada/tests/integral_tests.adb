with Ada.Numerics.Big_Numbers.Big_Integers;
with Ada.Strings.Unbounded;        use Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Exact;
with Ricemath_Algebras.Integral;   use Ricemath_Algebras.Integral;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;

package body Integral_Tests is
   use Ada.Numerics.Big_Numbers.Big_Integers;
   package C64 is new Ricemath_Algebras.Cd (Long_Float);

   function Ratios (V : Int_Array; Count : Positive) return Ratio_Array;
   function Ratios (V : Int_Array; Count : Positive) return Ratio_Array is
      R : Ratio_Array (0 .. Count - 1);
      E : Error;
   begin
      for I in R'Range loop
         Ricemath_Algebras.Exact.New_Ratio
           (To_Big_Integer (Integer (V (V'First + I))),
            To_Big_Integer (8),
            R (I),
            E);
      end loop;
      return R;
   end Ratios;

   function Norm (X : Int_Array) return Long_Long_Integer;
   function Norm (X : Int_Array) return Long_Long_Integer is
      S : Long_Long_Integer := 0;
   begin
      for V of X loop
         S := S + V * V;
      end loop;
      return S / 4;
   end Norm;

   --  The doubled product of two doubled elements.
   function Mul_I (Sig : Signature; X, Y : Int_Array) return Int_Array;
   function Mul_I (Sig : Signature; X, Y : Int_Array) return Int_Array is
      A, B, P : C64.Element (0 .. X'Length - 1) := [others => 0.0];
      R       : Int_Array (0 .. X'Length - 1);
      E       : Error;
   begin
      for I in R'Range loop
         A (I) := Long_Float (X (X'First + I));
         B (I) := Long_Float (Y (Y'First + I));
      end loop;
      C64.Mul (Sig, A, B, P, E);
      for I in R'Range loop
         R (I) := Long_Long_Integer (P (I)) / 2;
      end loop;
      return R;
   end Mul_I;

   procedure Check_Div (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Div (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given Hurwitz quaternions and octonions of order 1, when divided,
      --  then a = q b + r (or b q + r) and N(r) < N(b).
      type Case_Pair is array (1 .. 2) of Int_Array (0 .. 3);
      Cases : constant array (1 .. 3) of Case_Pair :=
        [[[7, 3, -5, 9], [2, 2, 0, 0]],
         [[20, -4, 6, 8], [1, 1, 1, 1]],
         [[100, 50, -30, 12], [3, 1, 1, 1]]];
      Q, R  : Int_Array (0 .. 3);
      E     : Error;
   begin
      for K in Cases'Range loop
         for Right in Boolean loop
            declare
               A : Int_Array renames Cases (K) (1);
               B : Int_Array renames Cases (K) (2);
            begin
               if Right then
                  Hurwitz_Div_Rem_Right (A, B, Q, R, E);
               else
                  Hurwitz_Div_Rem_Left (A, B, Q, R, E);
               end if;
               Assert (E.Kind = No_Error, "hurwitz div_rem error");
               declare
                  P : constant Int_Array :=
                    (if Right
                     then Mul_I (Quaternion, Q, B)
                     else Mul_I (Quaternion, B, Q));
               begin
                  for I in 0 .. 3 loop
                     Assert (P (I) + R (I) = A (I), "a = q b + r");
                  end loop;
               end;
               Assert (Norm (R) < Norm (B), "N(r) < N(b)");
            end;
         end loop;
      end loop;
      declare
         A      : constant Int_Array (0 .. 7) := [6, 2, 0, 4, 0, 0, 0, 0];
         B      : constant Int_Array (0 .. 7) := [2, 2, 0, 0, 0, 0, 0, 0];
         Q8, R8 : Int_Array (0 .. 7);
      begin
         Octonion_Div_Rem_Right (1, A, B, Q8, R8, E);
         Assert (E.Kind = No_Error and then Norm (R8) < Norm (B), "oct right");
         Octonion_Div_Rem_Left (1, A, B, Q8, R8, E);
         Assert (E.Kind = No_Error and then Norm (R8) < Norm (B), "oct left");
      end;
   end Check_Div;

   procedure Check_Nearest (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Nearest (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given a lattice point or the point 1/2 1/2 1/2 1/2, when searched,
      --  then the element is returned.
      Item : Int_Array (0 .. 3);
      Oct  : Int_Array (0 .. 7);
      E    : Error;
   begin
      Hurwitz_Nearest_Exact (Ratios ([8, 0, 0, 0], 4), Item, E);
      Assert (E.Kind = No_Error and then Item = [2, 0, 0, 0], "unit");
      Hurwitz_Nearest_Exact (Ratios ([4, 4, 4, 4], 4), Item, E);
      Assert (E.Kind = No_Error and then Item = [1, 1, 1, 1], "half");
      Octonion_Nearest_Exact (1, Ratios ([0, 0, 0, 0, 0, 0, 0, 0], 8), Oct, E);
      Assert (E.Kind = No_Error and then Oct = [0, 0, 0, 0, 0, 0, 0, 0], "0");
   end Check_Nearest;

   Seen : Natural := 0;
   procedure Count (X : Int_Array);
   procedure Count (X : Int_Array) is
      pragma Unreferenced (X);
   begin
      Seen := Seen + 1;
   end Count;
   procedure Each_H is new Hurwitz_For_Each (Count);
   procedure Each_O is new Octonion_For_Each (Count);

   procedure Check_Each (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Each (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given norm 1, when each element is visited, then there are 24
      --  Hurwitz units and 240 integral octonions of order 1.
      E : Error;
   begin
      Seen := 0;
      Each_H (1, E);
      Assert (E.Kind = No_Error and then Seen = 24, "24 units");
      Seen := 0;
      Each_O (1, 1, E);
      Assert (E.Kind = No_Error and then Seen = 240, "240 octonions");
      Each_H (0, E);
      Assert (E.Kind = Invalid_Input, "n = 0");
      Each_O (8, 1, E);
      Assert (E.Kind = Invalid_Input, "order");
      Each_H (Long_Long_Integer'Last, E);
      Assert (E.Kind = No_Value, "4 n overflow");
   end Check_Each;

   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given invalid input, when called, then Invalid_Input names it.
      Q, R   : Int_Array (0 .. 3);
      Q8, R8 : Int_Array (0 .. 7);
      Item   : Int_Array (0 .. 7);
      E      : Error;
   begin
      Hurwitz_Div_Rem_Right ([2, 0, 0, 0], [0, 0, 0, 0], Q, R, E);
      Assert (E.Kind = Invalid_Input, "zero b");
      Hurwitz_Div_Rem_Left ([1, 0, 0, 0], [2, 0, 0, 0], Q, R, E);
      Assert (E.Kind = Invalid_Input, "not Hurwitz");
      Octonion_Nearest_Exact
        (0, Ratios ([0, 0, 0, 0, 0, 0, 0, 0], 8), Item, E);
      Assert (E.Kind = Invalid_Input, "order");
      Octonion_Div_Rem_Right
        (8, [0, 0, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0, 0], Q8, R8, E);
      Assert (E.Kind = Invalid_Input, "order div");
      Hurwitz_Div_Rem_Right ([2, 0, 0], [2, 0, 0, 0], Q, R, E);
      Assert (E.Kind = Invalid_Input, "length");
   end Check_Errors;

   procedure Check_Big (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Big (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given fractions of any size, when divided, then the text is the
      --  exact quotient in lowest terms; bad text or a zero divisor gives an
      --  error.
      Item : Unbounded_String;
      E    : Error;
   begin
      Ricemath_Algebras.Exact.Big_Ratio_Quotient ("1", "3/9", Item, E);
      Assert (E.Kind = No_Error and then To_String (Item) = "3/1", "1 / 1/3");
      Ricemath_Algebras.Exact.Big_Ratio_Quotient
        ("-6/4", "100000000000000000000000000000000000000/3", Item, E);
      Assert
        (E.Kind = No_Error
         and then To_String (Item)
                  = "-9/200000000000000000000000000000000000000",
         "big");
      Ricemath_Algebras.Exact.Big_Ratio_Quotient ("1", "0", Item, E);
      Assert (E.Kind = No_Value, "zero divisor");
      Ricemath_Algebras.Exact.Big_Ratio_Quotient ("1/2", "x", Item, E);
      Assert (E.Kind = Invalid_Input, "bad text");
      Ricemath_Algebras.Exact.Big_Ratio_Quotient ("1/0", "1", Item, E);
      Assert (E.Kind = Invalid_Input, "zero denominator");
   end Check_Big;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Div'Access, "integral div_rem");
      Register_Routine (T, Check_Nearest'Access, "integral nearest_exact");
      Register_Routine (T, Check_Each'Access, "integral for_each");
      Register_Routine (T, Check_Errors'Access, "integral errors");
      Register_Routine (T, Check_Big'Access, "big ratio quotient");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Integral"));
end Integral_Tests;
