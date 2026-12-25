package body Ricemath_Algebras.Octonion_Table is
   Name_I   : aliased constant String := "i";
   Name_J   : aliased constant String := "j";
   Bad_Size : aliased constant String := "must be below 8";
   Bad_Pair : aliased constant String := "a pair of units is in no triple";

   function Unsigned_Xor (A, B : Natural) return Natural;
   function Doubling_Sign (A, B : Natural) return Integer;

   function Unsigned_Xor (A, B : Natural) return Natural is
      X   : Natural := A;
      Y   : Natural := B;
      R   : Natural := 0;
      Bit : Natural := 1;
   begin
      while X > 0 or else Y > 0 loop
         if (X mod 2) /= (Y mod 2) then
            R := R + Bit;
         end if;
         X := X / 2;
         Y := Y / 2;
         Bit := Bit * 2;
      end loop;
      return R;
   end Unsigned_Xor;

   type Triple is array (1 .. 3) of Natural;
   type Triples is array (1 .. 7) of Triple;

   Cycling_Triples : constant Triples :=
     [[1, 2, 4],
      [2, 3, 5],
      [3, 4, 6],
      [4, 5, 7],
      [5, 6, 1],
      [6, 7, 2],
      [7, 1, 3]];

   --  The sign of e_A e_B of the doubling table: the basis sign of the
   --  octonion signature (all three gammas are -1), as in Cd.Sign.
   function Doubling_Sign (A, B : Natural) return Integer is
      X : Natural := A;
      Y : Natural := B;
      S : Integer := 1;
      T : Natural;
   begin
      for K in reverse 1 .. 3 loop
         declare
            H  : constant Positive := 2**(K - 1);
            XH : constant Boolean := X >= H;
            YH : constant Boolean := Y >= H;
         begin
            X := X mod H;
            Y := Y mod H;
            if XH then
               S := S * (if YH then -1 else 1) * (if Y /= 0 then -1 else 1);
            end if;
            if YH then
               T := X;
               X := Y;
               Y := T;
            end if;
         end;
      end loop;
      return S;
   end Doubling_Sign;

   function Table_Product
     (Table : Table_Kind; I, J : Natural) return Product_Result is
   begin
      if I >= 8 then
         return
           (Err => Invalid (Name_I'Access, Bad_Size'Access), others => <>);
      elsif J >= 8 then
         return
           (Err => Invalid (Name_J'Access, Bad_Size'Access), others => <>);
      elsif I = 0 then
         return (Sign => 1, Index => J, Err => (Kind => No_Error));
      elsif J = 0 then
         return (Sign => 1, Index => I, Err => (Kind => No_Error));
      elsif I = J then
         return (Sign => -1, Index => 0, Err => (Kind => No_Error));
      end if;
      case Table is
         when Doubling =>
            return
              (Sign  => Doubling_Sign (I, J),
               Index => Unsigned_Xor (I, J),
               Err   => (Kind => No_Error));

         when Cycling  =>
            for T of Cycling_Triples loop
               for R in 1 .. 3 loop
                  declare
                     P : constant Natural := T (R);
                     Q : constant Natural := T (R mod 3 + 1);
                     U : constant Natural := T ((R + 1) mod 3 + 1);
                  begin
                     if P = I and then Q = J then
                        return (1, U, (Kind => No_Error));
                     elsif Q = I and then P = J then
                        return (-1, U, (Kind => No_Error));
                     end if;
                  end;
               end loop;
            end loop;
      end case;
      return (Err => Invalid (Name_I'Access, Bad_Pair'Access), others => <>);
   end Table_Product;
end Ricemath_Algebras.Octonion_Table;
