with Interfaces;
with Ricemath_Algebras.Cd;

package body Ricemath_Algebras.Properties is
   package C is new Ricemath_Algebras.Cd (Long_Float);
   use type Interfaces.Unsigned_32;

   function Xor_Index (I, J : Natural) return Natural
   is (Natural (Interfaces.Unsigned_32 (I) xor Interfaces.Unsigned_32 (J)));

   function S (Sg : Signature; I, J : Natural) return Integer
   is (C.Sign (Sg, I, J));

   function W (Sg : Signature; I : Natural) return Integer
   is (C.Weight (Sg, I));

   --  The associator coefficient; the result is in -2 .. 2.
   function Assoc (Sg : Signature; I, J, K : Natural) return Integer
   is (S (Sg, I, J)
       * S (Sg, Xor_Index (I, J), K)
       - S (Sg, J, K) * S (Sg, I, Xor_Index (J, K)));

   function Is_Commutative (Sg : Signature) return Boolean is
   begin
      for I in 0 .. Dim (Sg) - 1 loop
         for J in 0 .. Dim (Sg) - 1 loop
            if S (Sg, I, J) /= S (Sg, I => J, J => I) then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Is_Commutative;

   function Is_Associative (Sg : Signature) return Boolean is
   begin
      for I in 0 .. Dim (Sg) - 1 loop
         for J in 0 .. Dim (Sg) - 1 loop
            for K in 0 .. Dim (Sg) - 1 loop
               if Assoc (Sg, I, J, K) /= 0 then
                  return False;
               end if;
            end loop;
         end loop;
      end loop;
      return True;
   end Is_Associative;

   function Is_Alternative (Sg : Signature) return Boolean is
   begin
      for I in 0 .. Dim (Sg) - 1 loop
         for J in 0 .. Dim (Sg) - 1 loop
            for K in 0 .. Dim (Sg) - 1 loop
               if Assoc (Sg, I, J, K) + Assoc (Sg, I => J, J => I, K => K) /= 0
                 and then Assoc (Sg, I => K, J => I, K => J)
                          + Assoc (Sg, I => K, J => J, K => I)
                          /= 0
               then
                  return False;
               end if;
            end loop;
         end loop;
      end loop;
      return True;
   end Is_Alternative;

   function Is_Flexible (Sg : Signature) return Boolean is
   begin
      for I in 0 .. Dim (Sg) - 1 loop
         for J in 0 .. Dim (Sg) - 1 loop
            for K in 0 .. Dim (Sg) - 1 loop
               if Assoc (Sg, I, J, K) + Assoc (Sg, I => K, J => J, K => I) /= 0
               then
                  return False;
               end if;
            end loop;
         end loop;
      end loop;
      return True;
   end Is_Flexible;

   function Is_Composition (Sg : Signature) return Boolean is
      N  : constant Positive := Dim (Sg);
      J2 : Natural;
   begin
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            if W (Sg, Xor_Index (I, J)) * S (Sg, I, J) * S (Sg, I, J)
              /= W (Sg, I) * W (Sg, J)
            then
               return False;
            end if;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for I2 in I + 1 .. N - 1 loop
            for J in 0 .. N - 1 loop
               --  The xor constraint fixes J2; it stays below N.
               J2 := Xor_Index (Xor_Index (I, I2), J);
               if J < J2
                 and then W (Sg, Xor_Index (I, J))
                          * S (Sg, I, J)
                          * S (Sg, I2, J2)
                          + W (Sg, Xor_Index (I, J2))
                            * S (Sg, I, J2)
                            * S (Sg, I2, J)
                          /= 0
               then
                  return False;
               end if;
            end loop;
         end loop;
      end loop;
      return True;
   end Is_Composition;
end Ricemath_Algebras.Properties;
