package body Ricemath_Algebras.Expression is
   use type Interfaces.Unsigned_64;

   Name_Steps : aliased constant String := "steps";
   Name_N     : aliased constant String := "n";
   Name_Out   : aliased constant String := "out";
   Name_Word  : aliased constant String := "word";
   Range_Text : aliased constant String := "input number out of range";
   Few_Text   : aliased constant String := "too few elements on the stack";
   One_Text   : aliased constant String :=
     "the expression must leave exactly one element";
   N_Text     : aliased constant String := "at least one factor is needed";
   Small_Text : aliased constant String := "the output is too short";
   Shape_Text : aliased constant String := "not a bracketing";
   Kind_Text  : aliased constant String :=
     "not a bracketing: only Input and Mul steps";

   function Arity (S : Step) return Natural
   is (case S.Kind is
         when Input            => 0,
         when Neg | Conj | Inv => 1,
         when Mul | Add | Sub  => 2);

   procedure Check_Expression
     (Steps       : Step_Array;
      Input_Count : Natural;
      Stack_Size  : out Natural;
      Err         : out Error)
   is
      Depth : Natural := 0;
   begin
      Stack_Size := 0;
      Err := (Kind => No_Error);
      for S of Steps loop
         if S.Kind = Input and then S.Input_No >= Input_Count then
            Err := Invalid (Name_Steps'Access, Range_Text'Access);
            return;
         elsif Depth < Arity (S) then
            Err := Invalid (Name_Steps'Access, Few_Text'Access);
            return;
         end if;
         Depth := Depth - Arity (S) + 1;
         Stack_Size := Natural'Max (Stack_Size, Depth);
      end loop;
      if Depth /= 1 then
         Stack_Size := 0;
         Err := Invalid (Name_Steps'Access, One_Text'Access);
      end if;
   end Check_Expression;

   procedure Prepare
     (N : Natural; Item : Step_Array; Count : out Natural; Err : out Error);
   procedure Prepare
     (N : Natural; Item : Step_Array; Count : out Natural; Err : out Error) is
   begin
      Count := 0;
      Err := (Kind => No_Error);
      if N = 0 then
         Err := Invalid (Name_N'Access, N_Text'Access);
      elsif Item'Length < 2 * N - 1 then
         Err := Invalid (Name_Out'Access, Small_Text'Access);
      else
         Count := 2 * N - 1;
      end if;
   end Prepare;

   procedure Bracketing_Length
     (N : Natural; Count : out Natural; Err : out Error) is
   begin
      Count := 0;
      Err := (Kind => No_Error);
      if N = 0 then
         Err := Invalid (Name_N'Access, N_Text'Access);
      else
         Count := 2 * N - 1;
      end if;
   end Bracketing_Length;

   procedure Left_Bracketing
     (N : Natural; Item : out Step_Array; Count : out Natural; Err : out Error)
   is
   begin
      Item := [others => (Input, 0)];
      Prepare (N, Item, Count, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. Count - 1 loop
         if I = 0 then
            Item (Item'First) := (Input, 0);
         elsif I mod 2 = 1 then
            Item (Item'First + I) := (Input, I / 2 + 1);
         else
            Item (Item'First + I) := (Mul, 0);
         end if;
      end loop;
   end Left_Bracketing;

   procedure Right_Bracketing
     (N : Natural; Item : out Step_Array; Count : out Natural; Err : out Error)
   is
   begin
      Item := [others => (Input, 0)];
      Prepare (N, Item, Count, Err);
      if Err.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. Count - 1 loop
         if I < N then
            Item (Item'First + I) := (Input, I);
         else
            Item (Item'First + I) := (Mul, 0);
         end if;
      end loop;
   end Right_Bracketing;

   --  The recursion halves N each time, so its depth is at most log2 (N) + 1.
   pragma
     Annotate
       (gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "halving recursion with a depth limit");
   procedure Fill_Balanced
     (First, N : Natural; Item : in out Step_Array; Pos : in out Natural);
   procedure Fill_Balanced
     (First, N : Natural; Item : in out Step_Array; Pos : in out Natural) is
   begin
      if N = 1 then
         Item (Item'First + Pos) := (Input, First);
         Pos := Pos + 1;
      else
         Fill_Balanced (First, N / 2, Item, Pos);
         Fill_Balanced (First + N / 2, N - N / 2, Item, Pos);
         Item (Item'First + Pos) := (Mul, 0);
         Pos := Pos + 1;
      end if;
   end Fill_Balanced;
   pragma Annotate (gnatcheck, Exempt_Off, "Recursive_Subprograms");

   procedure Balanced_Bracketing
     (N : Natural; Item : out Step_Array; Count : out Natural; Err : out Error)
   is
      Pos : Natural := 0;
   begin
      Item := [others => (Input, 0)];
      Prepare (N, Item, Count, Err);
      if Err.Kind = No_Error then
         Fill_Balanced (0, N, Item, Pos);
      end if;
   end Balanced_Bracketing;

   function Gcd (A, B : Interfaces.Unsigned_64) return Interfaces.Unsigned_64;
   function Gcd (A, B : Interfaces.Unsigned_64) return Interfaces.Unsigned_64
   is
      X : Interfaces.Unsigned_64 := A;
      Y : Interfaces.Unsigned_64 := B;
      T : Interfaces.Unsigned_64;
   begin
      while Y /= 0 loop
         T := X mod Y;
         X := Y;
         Y := T;
      end loop;
      return X;
   end Gcd;

   procedure Bracketing_Count
     (N : Natural; Count : out Interfaces.Unsigned_64; Ok : out Boolean)
   is
      C : Interfaces.Unsigned_64 := 1;
   begin
      Count := 0;
      Ok := False;
      if N < 1 then
         return;
      end if;
      --  C(i+1) = C(i) * 2 (2i+1) / (i+2); the division is exact. Cancel
      --  the common factor first so that no 128 bit product is needed.
      for I in 0 .. N - 2 loop
         declare
            M : constant Interfaces.Unsigned_64 :=
              2 * (2 * Interfaces.Unsigned_64 (I) + 1);
            D : constant Interfaces.Unsigned_64 :=
              Interfaces.Unsigned_64 (I) + 2;
            G : constant Interfaces.Unsigned_64 := Gcd (C, D);
            Q : constant Interfaces.Unsigned_64 := M / (D / G);
         begin
            if Q /= 0 and then C / G > Interfaces.Unsigned_64'Last / Q then
               return;
            end if;
            C := (C / G) * Q;
         end;
      end loop;
      Count := C;
      Ok := True;
   end Bracketing_Count;

   procedure Next_Bracketing
     (Word : in out Step_Array; Changed : out Boolean; Err : out Error)
   is
      Height  : Natural := 0;
      Bp      : Natural := 0;
      Bleaves : Natural := 0;
      Found   : Boolean := False;
      Len     : constant Natural := Word'Length;
   begin
      Changed := False;
      Err := (Kind => No_Error);
      for P in 0 .. Len - 1 loop
         case Word (Word'First + P).Kind is
            when Input  =>
               if Height >= 2 then
                  declare
                     H     : constant Natural := Height - 1;
                     R     : constant Natural := Len - P - 1;
                     Two_A : constant Integer := R + 1 - H;
                  begin
                     if Two_A >= 0
                       and then Two_A mod 2 = 0
                       and then Two_A / 2 <= R
                     then
                        Bp := P;
                        Bleaves := Two_A / 2;
                        Found := True;
                     end if;
                  end;
               end if;
               Height := Height + 1;

            when Mul    =>
               if Height < 2 then
                  Err := Invalid (Name_Word'Access, Shape_Text'Access);
                  return;
               end if;
               Height := Height - 1;

            when others =>
               Err := Invalid (Name_Word'Access, Kind_Text'Access);
               return;
         end case;
      end loop;
      if Height /= 1 then
         Err := Invalid (Name_Word'Access, Shape_Text'Access);
         return;
      end if;
      if not Found then
         return;
      end if;
      for I in Bp .. Len - 1 loop
         if I = Bp or else I > Bp + Bleaves then
            Word (Word'First + I) := (Mul, 0);
         else
            Word (Word'First + I) := (Input, 0);
         end if;
      end loop;
      declare
         K : Natural := 0;
      begin
         for S of Word loop
            if S.Kind = Input then
               S.Input_No := K;
               K := K + 1;
            end if;
         end loop;
      end;
      Changed := True;
   end Next_Bracketing;
end Ricemath_Algebras.Expression;
