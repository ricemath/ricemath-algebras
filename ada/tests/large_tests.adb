with Fixture;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Algebras.Errors; use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Large;

package body Large_Tests is
   package L32 is new Ricemath_Algebras.Large (Float);
   package L64 is new Ricemath_Algebras.Large (Long_Float);

   generic
      type Real is digits <>;
      with package L is new Ricemath_Algebras.Large (Real);
      Tolerance : Long_Float;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);

      function Numbers (S : String) return L.Element;
      function Gammas (S : String) return L.Gamma_List;
      function Close (Got : Real; Want : Long_Float) return Boolean;

      function Numbers (S : String) return L.Element is
         Parts : constant Fixture.Field_Vectors.Vector :=
           Fixture.Split (S, ' ');
         V     : L.Element (0 .. Natural (Parts.Length) - 1);
      begin
         for I in V'Range loop
            V (I) := Real (Fixture.Parse_Float (Parts (I + 1)));
         end loop;
         return V;
      end Numbers;

      function Gammas (S : String) return L.Gamma_List is
         V : constant L.Element := Numbers (S);
         G : L.Gamma_List (1 .. V'Length);
      begin
         for I in G'Range loop
            G (I) := Integer (V (I - 1));
         end loop;
         return G;
      end Gammas;

      function Close (Got : Real; Want : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Want) <= Tolerance * (1.0 + abs (Want)));

      Table : constant Fixture.Table :=
        Fixture.Read ("tests/fixtures/large.tsv");
      Rows  : Natural := 0;
      Err   : Error;
   begin
      for Row of Table.Rows loop
         declare
            function F (N : String) return String
            is (Row (Fixture.Col (Table, N)));
            Name : constant String := F ("function");
         begin
            if Name /= "large_work_len" then
               declare
                  G    : constant L.Gamma_List := Gammas (F ("gammas"));
                  Want : constant L.Element := Numbers (F ("product"));
                  N    : constant Natural := 2**G'Length;
                  Item : L.Element (0 .. N - 1) := [others => 0.0];
                  Work : L.Element (0 .. L.Work_Len (N) - 1);
                  Cnt  : L.Count;
                  Norm : Real;
               begin
                  if Name = "large_fast_multiplication_count" then
                     L.Fast_Multiplication_Count (G, Cnt, Err);
                     Assert (Long_Float (Cnt) = Long_Float (Want (0)), Name);
                  elsif Name = "large_multiplication_count" then
                     L.Multiplication_Count (G, Cnt, Err);
                     Assert (Long_Float (Cnt) = Long_Float (Want (0)), Name);
                  elsif Name = "norm_large" then
                     L.Norm (G, Numbers (F ("a")), Norm, Err);
                     Assert (Close (Norm, Long_Float (Want (0))), Name);
                  elsif Name = "conj_large" then
                     L.Conj (G, Numbers (F ("a")), Item, Err);
                  elsif Name = "mul_large_direct" then
                     L.Mul_Direct
                       (G, Numbers (F ("a")), Numbers (F ("b")), Item, Err);
                  elsif Name = "mul_large_fast" then
                     L.Mul_Fast
                       (G,
                        Numbers (F ("a")),
                        Numbers (F ("b")),
                        Item,
                        Work,
                        Err);
                  else
                     L.Mul
                       (G,
                        Numbers (F ("a")),
                        Numbers (F ("b")),
                        Item,
                        Work,
                        Err);
                  end if;
                  Assert (Err.Kind = No_Error, Name & " error");
                  if Name
                     in "conj_large"
                      | "mul_large"
                      | "mul_large_fast"
                      | "mul_large_direct"
                  then
                     for I in Want'Range loop
                        Assert
                          (Close (Item (I), Long_Float (Want (I))),
                           Name & " value");
                     end loop;
                  end if;
               end;
            else
               declare
                  Lv   : constant Natural :=
                    Natural (Numbers (F ("levels")) (0));
                  Want : constant L.Element := Numbers (F ("product"));
               begin
                  Assert
                    (L.Work_Len (2**Lv) = Natural (Want (0)), "work length");
               end;
            end if;
            Rows := Rows + 1;
         end;
      end loop;
      Assert (Rows = 162, "row count");
      declare
         A    : constant L.Element := [1.0, 2.0, 3.0, 4.0];
         Item : L.Element (0 .. 3) := [others => 0.0];
         Work : L.Element (0 .. 7) := [others => 0.0];
         Big  : constant L.Element := [Real'Last, 1.0];
      begin
         L.Mul ([-1, 0], A, A, Item, Work, Err);
         Assert
           (Err.Kind = Invalid_Input and then Err.Name.all = "gammas",
            "bad gamma");
         L.Mul_Fast ([-1, -1], A, A, Item, Work (0 .. 2), Err);
         Assert
           (Err.Kind = Invalid_Input and then Err.Name.all = "work",
            "short work");
         L.Mul ([-1, -1], A (0 .. 2), A, Item, Work, Err);
         Assert (Err.Kind = Invalid_Input, "wrong length");
         L.Mul ([-1], Big, Big, Item (0 .. 1), Work (0 .. 3), Err);
         Assert (Err.Kind = No_Value, "overflow");
         Assert (L.Work_Len (3) = 0 and then L.Work_Len (8192) = 0, "bad N");
      end;
   end Run;

   procedure Check_F32 is new Run (Float, L32, 1.0e-3);
   procedure Check_F64 is new Run (Long_Float, L64, 1.0e-9);

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_F32'Access, "large f32 fixtures and units");
      Register_Routine (T, Check_F64'Access, "large f64 fixtures and units");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Large"));
end Large_Tests;
