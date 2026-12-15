with Ricemath_Algebras.Real_Types;

package body Ricemath_Algebras.Split_Quaternion is
   package F is new Ricemath_Algebras.Real_Types (Real);
   Arithmetic_Failure : exception;

   Name_Q     : aliased constant String := "q";
   Name_M     : aliased constant String := "m";
   Bad_Finite : aliased constant String := "a coefficient is NaN or infinite";

   function Checked (X : Real) return Real
   is (if F.Is_Finite (X) then X else raise Arithmetic_Failure);
   function Add (X, Y : Real) return Real
   is (Checked (X + Y));
   function Sub (X, Y : Real) return Real
   is (Checked (X - Y));
   function Mul (X, Y : Real) return Real
   is (Checked (X * Y));

   function Finite (Q : Quad) return Boolean
   is (for all V of Q => F.Is_Finite (V));

   function Bad (Name : Text) return Result
   is (Item => [others => 0.0], Err => Invalid (Name, Bad_Finite'Access));

   --  Integer helpers: each test is made before the operation.
   Hi : constant Long_Long_Integer := Long_Long_Integer'Last;
   Lo : constant Long_Long_Integer := Long_Long_Integer'First;
   function Add_Fits (A, B : Long_Long_Integer) return Boolean
   is (if B > 0 then A <= Hi - B else A >= Lo - B);
   function Sub_Fits (A, B : Long_Long_Integer) return Boolean
   is (if B < 0 then A <= Hi + B else A >= Lo + B);
   function Mul_Fits (A, B : Long_Long_Integer) return Boolean
   is (A = 0 or else B = 0 or else (abs A <= Hi and then abs B <= Hi / abs A));
   --  abs of Long_Long_Integer'First is excluded by the range test:
   --  the first value would raise, so it is handled apart.

   function To_Matrix (Q : Quad) return Result is
   begin
      if not Finite (Q) then
         return Bad (Name_Q'Access);
      end if;
      return
        (Item =>
           [Add (Q (1), Q (4)),
            Add (Q (2), Q (3)),
            Sub (Q (3), Q (2)),
            Sub (Q (1), Q (4))],
         Err  => (Kind => No_Error));
   exception
      when Arithmetic_Failure =>
         return (Item => [others => 0.0], Err => Overflow);
   end To_Matrix;

   function To_Matrix (Q : Int_Quad) return Int_Result is
      Fits : constant Boolean :=
        Add_Fits (Q (1), Q (4))
        and then Add_Fits (Q (2), Q (3))
        and then Sub_Fits (Q (3), Q (2))
        and then Sub_Fits (Q (1), Q (4));
   begin
      if not Fits then
         return (Item => [others => 0], Err => Overflow);
      end if;
      return
        (Item => [Q (1) + Q (4), Q (2) + Q (3), Q (3) - Q (2), Q (1) - Q (4)],
         Err  => (Kind => No_Error));
   end To_Matrix;

   function From_Matrix (M : Quad) return Result is
   begin
      if not Finite (M) then
         return Bad (Name_M'Access);
      end if;
      return
        (Item =>
           [Mul (Add (M (1), M (4)), 0.5),
            Mul (Sub (M (2), M (3)), 0.5),
            Mul (Add (M (2), M (3)), 0.5),
            Mul (Sub (M (1), M (4)), 0.5)],
         Err  => (Kind => No_Error));
   exception
      when Arithmetic_Failure =>
         return (Item => [others => 0.0], Err => Overflow);
   end From_Matrix;

   function Kind (Q : Int_Quad) return Kind_Result is
      P, N, X : Long_Long_Integer;
   begin
      for I in 2 .. 4 loop
         if Q (I) = Lo or else not Mul_Fits (Q (I), Q (I)) then
            return (Class => 0, Err => Overflow);
         end if;
      end loop;
      P := Q (2) * Q (2);
      N := Q (3) * Q (3);
      X := Q (4) * Q (4);
      if not Sub_Fits (P, N) then
         return (Class => 0, Err => Overflow);
      end if;
      if not Sub_Fits (P - N, X) then
         return (Class => 0, Err => Overflow);
      end if;
      declare
         Norm : constant Long_Long_Integer := P - N - X;
      begin
         return
           (Class => (if Norm > 0 then 1 elsif Norm < 0 then -1 else 0),
            Err   => (Kind => No_Error));
      end;
   end Kind;

   function Kind (Q : Quad) return Kind_Result is
      Positive_Part, Negative_Part, Mixed_Square, Norm : Real;
   begin
      if not Finite (Q) then
         return
           (Class => 0, Err => Invalid (Name_Q'Access, Bad_Finite'Access));
      end if;
      Positive_Part := Mul (Q (2), Q (2));
      Negative_Part := Mul (Q (3), Q (3));
      Mixed_Square := Mul (Q (4), Q (4));
      Norm := Sub (Sub (Positive_Part, Negative_Part), Mixed_Square);
      return
        (Class => (if Norm > 0.0 then 1 elsif Norm < 0.0 then -1 else 0),
         Err   => (Kind => No_Error));
   exception
      when Arithmetic_Failure =>
         return (Class => 0, Err => Overflow);
   end Kind;
end Ricemath_Algebras.Split_Quaternion;
