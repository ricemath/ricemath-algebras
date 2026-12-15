--  Ada adaptation of libm 0.2.16 ilogb, ilogbf and generic/scalbn.
--  The MIT notice is in LIBM-LICENSE.txt.
with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Algebras.Real_Types is

   use Interfaces;

   function Short_Bits is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function Long_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function Short_Value is new Ada.Unchecked_Conversion (Unsigned_32, Float);
   function Long_Value is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   Fraction_Bits : constant Natural := Mantissa_Digits - 1;
   Bias          : constant Integer :=
     (if Mantissa_Digits = 24 then 127 else 1023);
   Max_Field     : constant Unsigned_64 := Unsigned_64 (2 * Bias + 1);

   function Bits (X : Real) return Unsigned_64;
   function Value (B : Unsigned_64) return Real;

   function Bits (X : Real) return Unsigned_64
   is (if Mantissa_Digits = 24
       then Unsigned_64 (Short_Bits (Float (X)))
       else Long_Bits (Long_Float (X)));

   function Value (B : Unsigned_64) return Real
   is (if Mantissa_Digits = 24
       then Real (Short_Value (Unsigned_32 (B)))
       else Real (Long_Value (B)));

   function Abs_Value (X : Real) return Real
   is (Value (Bits (X) and (Shift_Left (1, Real'Size - 1) - 1)));

   function Is_Finite (X : Real) return Boolean
   is ((Shift_Right (Bits (X), Fraction_Bits) and Max_Field) /= Max_Field);

   function Exponent (X : Real) return Integer is
      B        : constant Unsigned_64 := Bits (X);
      E        : constant Integer :=
        Integer (Shift_Right (B, Fraction_Bits) and Max_Field);
      Fraction : Unsigned_64 := B and (Shift_Left (1, Fraction_Bits) - 1);
      Result   : Integer := -Bias;
   begin
      if E = 0 then
         if Fraction = 0 then
            return Integer'First;
         end if;
         while Fraction < Shift_Left (1, Fraction_Bits - 1) loop
            Result := Result - 1;
            Fraction := Shift_Left (Fraction, 1);
         end loop;
         return Result;
      elsif E = Integer (Max_Field) then
         return (if Fraction = 0 then Integer'Last else Integer'First);
      end if;
      return E - Bias;
   end Exponent;

   function Scale2 (X : Real; E : Integer) return Real is
      Y     : Real := X;
      N     : Integer := E;
      Low   : constant Integer := 1 - Bias;
      High  : constant Real :=
        Value (Shift_Left (Unsigned_64 (2 * Bias), Fraction_Bits));
      Small : constant Real := Min_Positive * Real (2.0**Mantissa_Digits);
      Add   : constant Integer := -Low - Mantissa_Digits;
   begin
      if N > Bias then
         Y := Y * High;
         N := N - Bias;
         if N > Bias then
            Y := Y * High;
            N := N - Bias;
            N := Integer'Min (N, Bias);
         end if;
      elsif N < Low then
         Y := Y * Small;
         N := N + Add;
         if N < Low then
            Y := Y * Small;
            N := N + Add;
            N := Integer'Max (N, Low);
         end if;
      end if;
      return Y * Value (Shift_Left (Unsigned_64 (Bias + N), Fraction_Bits));
   end Scale2;

end Ricemath_Algebras.Real_Types;
