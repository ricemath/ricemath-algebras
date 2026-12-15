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

end Replay;
