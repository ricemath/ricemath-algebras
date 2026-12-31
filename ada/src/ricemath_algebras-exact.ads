--  Reduced fractions with the i128 range of the Rust Ratio.
--  Citation: definitions; read: none; locator: missing.

with Ada.Numerics.Big_Numbers.Big_Integers;
use Ada.Numerics.Big_Numbers.Big_Integers;
with Ada.Strings.Unbounded;
with Ricemath_Algebras.Errors;

package Ricemath_Algebras.Exact
  with
    SPARK_Mode => Off
    --  Big_Integers use controlled types.
is

   Ratio_Error : exception;
   --  Raised by an operator when the result does not fit or divides by zero.

   type Ratio is private;
   --  A reduced fraction with a positive denominator. The default is zero.

   Zero : constant Ratio;
   One  : constant Ratio;

   procedure New_Ratio
     (Numerator   : Big_Integer;
      Denominator : Big_Integer;
      Value       : out Ratio;
      Error       : out Errors.Error);
   --  Invalid_Input for a zero denominator; No_Value when the reduced
   --  numerator or denominator is outside the i128 range.

   function Numerator (R : Ratio) return Big_Integer;
   function Denominator (R : Ratio) return Big_Integer;

   procedure Inverse (R : Ratio; Value : out Ratio; Error : out Errors.Error);
   --  No_Value for zero or a result outside the range.

   procedure Checked_Add
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error);
   procedure Checked_Sub
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error);
   procedure Checked_Mul
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error);
   procedure Checked_Div
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error);

   function "+" (A, B : Ratio) return Ratio;
   function "-" (A, B : Ratio) return Ratio;
   function "*" (A, B : Ratio) return Ratio;
   function "/" (A, B : Ratio) return Ratio;
   function "-" (A : Ratio) return Ratio;
   function "<" (A, B : Ratio) return Boolean;
   function "<=" (A, B : Ratio) return Boolean;
   function ">" (A, B : Ratio) return Boolean;
   function ">=" (A, B : Ratio) return Boolean;
   --  The operators raise Ratio_Error where a Checked_ procedure gives an
   --  error.

   procedure Big_Ratio_Normalize
     (X     : String;
      Item  : out Ada.Strings.Unbounded.Unbounded_String;
      Error : out Errors.Error);
   --  The fraction X (text "p/q" or "p") in lowest terms as "p/q".
   --  Invalid_Input names x.

   procedure Big_Ratio_Quotient
     (X, Y  : String;
      Item  : out Ada.Strings.Unbounded.Unbounded_String;
      Error : out Errors.Error);
   --  The exact quotient of two fractions of any size, as the text "p/q" in
   --  lowest terms. X and Y are decimal text "p/q" or "p" (an optional sign
   --  and digits; q must be positive). Invalid_Input names x or y. No_Value
   --  when Y is zero.

private

   type Ratio is record
      Num : Big_Integer := To_Big_Integer (0);
      Den : Big_Integer := To_Big_Integer (1);
   end record;

   Zero : constant Ratio := (others => <>);
   One  : constant Ratio :=
     (Num => To_Big_Integer (1), Den => To_Big_Integer (1));

end Ricemath_Algebras.Exact;
