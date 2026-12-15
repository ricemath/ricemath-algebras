with Fixture;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;
--  Comparison rules of the replay helpers of tests/common/.
--  A result passes when its bits equal the wanted bits, or when
--  |y - o| <= k * eps * scale (a NaN never passes the bound).

generic
   type Real is digits <>;
package Replay with
    SPARK_Mode => Off
    --  The unit does float arithmetic.
is

   function Same_Bits (A, B : Real) return Boolean;
   --  True when both values have the same bits (NaN with NaN too).

   function Within (Err, Bound : Long_Float) return Boolean;
   --  Err <= Bound, and false for NaN.

   function Bound_Of (K, Scale : Long_Float) return Long_Float;
   --  K * eps * Scale, with eps the machine epsilon of Real.

   function Accepts (Got : Real; Want, K, Scale : Long_Float) return Boolean;
   --  Equal bits, or the error is inside the bound of the row.

   function Signature_Of
     (S : String) return Ricemath_Algebras.Signatures.Signature;
   function Matches
     (S : String; E : Ricemath_Algebras.Errors.Error) return Boolean;
   generic
      type Element is array (Natural range <>) of Real;
      with function Selected (Name : String) return Boolean;
      with
        procedure Evaluate
          (Name : String;
           Sig  : Ricemath_Algebras.Signatures.Signature;
           Args : Fixture.Field_Vectors.Vector;
           V    : in out Element;
           N    : in out Natural;
           E    : out Ricemath_Algebras.Errors.Error);
   procedure Fixtures
     (Path : String; Expected : Natural; Exact : Boolean := False);
   generic
      type Element is array (Natural range <>) of Real;
   function Values (S : String) return Element;
end Replay;
