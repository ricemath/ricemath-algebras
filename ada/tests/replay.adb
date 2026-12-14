with Ada.Unchecked_Conversion;
with Interfaces;

package body Replay is

   type Bits_Type is
     array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;

   function To_Bits is new Ada.Unchecked_Conversion (Real, Bits_Type);

   function Same_Bits (A, B : Real) return Boolean
   is (To_Bits (A) = To_Bits (B));

   function Within (Err, Bound : Long_Float) return Boolean
   is (Err <= Bound);
   --  A comparison with NaN is false.

   function Bound_Of (K, Scale : Long_Float) return Long_Float
   is (K * Long_Float (Real'Epsilon) * Scale);

   function Accepts (Got, Want : Real; K, Scale : Long_Float) return Boolean is
   begin
      if Same_Bits (Got, Want) then
         return True;
      end if;
      if Got /= Got or else Want /= Want then
         return False;
      end if;
      if Got > Real'Last or else Got < -Real'Last
        or else Want > Real'Last or else Want < -Real'Last
      then
         return False;
      end if;
      return
        Within
          (abs (Long_Float (Got) - Long_Float (Want)), Bound_Of (K, Scale));
   end Accepts;

end Replay;
