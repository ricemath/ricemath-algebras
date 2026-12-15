with Ada.Unchecked_Conversion;
with Interfaces;

package body Replay is

   type Bits_Type is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;

   function To_Bits is new Ada.Unchecked_Conversion (Real, Bits_Type);

   function Same_Bits (A, B : Real) return Boolean
   is (To_Bits (A) = To_Bits (B));

   function Within (Err, Bound : Long_Float) return Boolean
   is (Err <= Bound);
   --  A comparison with NaN is false.

   function Bound_Of (K, Scale : Long_Float) return Long_Float
   is (K * Long_Float (Real'Epsilon) * Scale);

   function Accepts (Got : Real; Want, K, Scale : Long_Float) return Boolean is
      function Long_Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
      Wide : constant Long_Float := Long_Float (Got);
   begin
      if Long_Bits (Wide) = Long_Bits (Want) then
         return True;
      end if;
      if Got /= Got or else Want /= Want then
         return False;
      end if;
      if Got > Real'Last
        or else Got < -Real'Last
        or else Want > Long_Float'Last
        or else Want < -Long_Float'Last
      then
         return False;
      end if;
      return Within (abs (Wide - Want), Bound_Of (K, Scale));
   end Accepts;

end Replay;
