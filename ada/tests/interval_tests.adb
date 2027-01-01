with AUnit.Assertions;             use AUnit.Assertions;
with Ricemath_Algebras.Errors;     use Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures; use Ricemath_Algebras.Signatures;
with Ricemath_Algebras.Interval;
with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Expression; use Ricemath_Algebras.Expression;
with Fixture;
with Interfaces;

package body Interval_Tests is
   package I64 is new Ricemath_Algebras.Interval (Long_Float);
   package C64 is new Ricemath_Algebras.Cd (Long_Float);
   use I64;

   function Holds (V : Bounds; X : Long_Float) return Boolean
   is (V.Lo <= X and then X <= V.Hi);

   procedure Check_Mul (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Mul (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given quaternion intervals, when multiplied, then each product of
      --  sample elements lies in the result.
      A     : constant Bounds_Array (0 .. 3) :=
        [(1.0, 1.5), (-2.0, -1.0), (0.5, 0.5), (-0.25, 0.25)];
      B     : constant Bounds_Array (0 .. 3) :=
        [(0.5, 1.0), (0.0, 1.0), (-1.0, 1.0), (2.0, 3.0)];
      Out_I : Bounds_Array (0 .. 3);
      E     : Error;
   begin
      I64.Interval_Mul (Quaternion, A, B, Out_I, E);
      Assert (E.Kind = No_Error, "interval_mul error");
      for Step in 0 .. 2 loop
         declare
            Pick    : constant Long_Float := Long_Float (Step) / 2.0;
            X, Y, Z : C64.Element (0 .. 3);
         begin
            for I in 0 .. 3 loop
               X (I) := A (I).Lo + Pick * (A (I).Hi - A (I).Lo);
               Y (I) := B (I).Lo + Pick * (B (I).Hi - B (I).Lo);
            end loop;
            C64.Mul (Quaternion, X, Y, Z, E);
            Assert (E.Kind = No_Error, "mul error");
            for I in 0 .. 3 loop
               Assert (Holds (Out_I (I), Z (I)), "product outside interval");
            end loop;
         end;
      end loop;
      --  Given exact points, then the result is the exact point product.
      I64.Interval_Mul
        (Quaternion,
         [(0.0, 0.0), (1.0, 1.0), (0.0, 0.0), (0.0, 0.0)],
         [(0.0, 0.0), (0.0, 0.0), (1.0, 1.0), (0.0, 0.0)],
         Out_I,
         E);
      Assert
        (E.Kind = No_Error and then Out_I (3) = (1.0, 1.0), "i j is not k");
   end Check_Mul;

   procedure Check_Norm (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Norm (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given the interval [-2, 1] and 3, when the norm is taken, then it
      --  holds 9 .. 13 and is not wider than 0.1 at each end.
      N : Bounds;
      E : Error;
   begin
      I64.Interval_Norm (Complex, [(-2.0, 1.0), (3.0, 3.0)], N, E);
      Assert (E.Kind = No_Error, "norm error");
      Assert (N.Lo <= 9.0 and then N.Lo >= 8.9, "norm low end");
      Assert (N.Hi >= 13.0 and then N.Hi <= 13.1, "norm high end");
   end Check_Norm;

   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given a wrong length, an inverted interval or an overflow, when
      --  called, then the error is of the kind of the folder.
      Ok    : constant Bounds_Array (0 .. 1) := [(0.0, 1.0), (0.0, 1.0)];
      Out_I : Bounds_Array (0 .. 1);
      N     : Bounds;
      E     : Error;
      Huge  : Long_Float := Long_Float'Last;
      Big   : constant Bounds_Array (0 .. 1) :=
        [(1.0E200, 1.0E200), (1.0E200, 1.0E200)];
   begin
      I64.Interval_Mul (Complex, Ok (0 .. 0), Ok, Out_I, E);
      Assert (E.Kind = Invalid_Input, "length");
      I64.Interval_Mul (Complex, Ok, [(2.0, 1.0), (0.0, 1.0)], Out_I, E);
      Assert (E.Kind = Invalid_Input, "inverted");
      Huge := Huge * 2.0;
      I64.Interval_Norm (Complex, [(0.0, Huge), (0.0, 1.0)], N, E);
      Assert (E.Kind = Invalid_Input, "not finite");
      I64.Interval_Norm (Complex, Big, N, E);
      Assert (E.Kind = No_Value, "overflow");
   end Check_Errors;

   --  A parser of the expressions of docs/expressions-for-hand-check.tsv.
   type Parser is record
      Text  : String (1 .. 80) := [others => ' '];
      Len   : Natural := 0;
      Pos   : Natural := 1;
      Steps : Step_Array (0 .. 63);
      Count : Natural := 0;
   end record;

   procedure Push (P : in out Parser; S : Step);
   procedure Push (P : in out Parser; S : Step) is
   begin
      P.Steps (P.Count) := S;
      P.Count := P.Count + 1;
   end Push;

   function Peek (P : Parser) return Character
   is (if P.Pos <= P.Len then P.Text (P.Pos) else ASCII.NUL);

   procedure Parse_Expr (P : in out Parser);

   procedure Parse_Atom (P : in out Parser);
   procedure Parse_Atom (P : in out Parser) is
   begin
      if Peek (P) = '-' then
         P.Pos := P.Pos + 1;
         Parse_Atom (P);
         Push (P, (Neg, 0));
      elsif Peek (P) = '(' then
         P.Pos := P.Pos + 1;
         Parse_Expr (P);
         P.Pos := P.Pos + 1;
      elsif P.Text (P.Pos) in 'c' | 'i' then
         declare
            K : constant Step_Kind :=
              (if P.Text (P.Pos) = 'c' then Conj else Inv);
         begin
            while Peek (P) /= '(' loop
               P.Pos := P.Pos + 1;
            end loop;
            P.Pos := P.Pos + 1;
            Parse_Expr (P);
            P.Pos := P.Pos + 1;
            Push (P, (K, 0));
         end;
      else
         P.Pos := P.Pos + 1;
         declare
            Q : constant Natural := P.Pos;
         begin
            while Peek (P) in '0' .. '9' loop
               P.Pos := P.Pos + 1;
            end loop;
            Push (P, (Input, Natural'Value (P.Text (Q .. P.Pos - 1))));
         end;
      end if;
   end Parse_Atom;

   procedure Parse_Term (P : in out Parser);
   procedure Parse_Term (P : in out Parser) is
   begin
      Parse_Atom (P);
      while Peek (P) = '*' loop
         P.Pos := P.Pos + 1;
         Parse_Atom (P);
         Push (P, (Mul, 0));
      end loop;
   end Parse_Term;

   procedure Parse_Expr (P : in out Parser) is
   begin
      Parse_Term (P);
      while Peek (P) in '+' | '-' loop
         declare
            K : constant Step_Kind := (if Peek (P) = '+' then Add else Sub);
         begin
            P.Pos := P.Pos + 1;
            Parse_Term (P);
            Push (P, (K, 0));
         end;
      end loop;
   end Parse_Expr;

   function Floats (Field : String) return Bounds_Array;
   function Floats (Field : String) return Bounds_Array is
      V : constant Fixture.Field_Vectors.Vector := Fixture.Split (Field, ',');
      R : Bounds_Array (0 .. Natural (V.Length) - 1);
   begin
      for I in R'Range loop
         declare
            X : constant Long_Float := Fixture.Parse_Float (V (I + 1));
         begin
            R (I) := (X, X);
         end;
      end loop;
      return R;
   end Floats;

   procedure Check_Hand_Table (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Hand_Table (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given the rows of docs/expressions-for-hand-check.tsv, when each
      --  expression is evaluated on point intervals, then every exact value
      --  lies inside the result.
      Tab  : constant Fixture.Table :=
        Fixture.Read ("docs/expressions-for-hand-check.tsv");
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            P     : Parser;
            Ex    : constant String := Row (2);
            Ins   : Bounds_Array (0 .. 23);
            Want  : constant Bounds_Array := Floats (Row (6));
            Got   : Bounds_Array (0 .. 7);
            Stack : Natural;
            E     : Error;
         begin
            P.Len := Ex'Length;
            P.Text (1 .. P.Len) := Ex;
            Parse_Expr (P);
            for K in 0 .. 2 loop
               Ins (K * 8 .. K * 8 + 7) := Floats (Row (3 + K));
            end loop;
            Check_Expression (P.Steps (0 .. P.Count - 1), 3, Stack, E);
            Assert (E.Kind = No_Error, "check " & Row (1));
            I64.Interval_Evaluate
              (Octonion, P.Steps (0 .. P.Count - 1), 3, Ins, Got, E);
            Assert (E.Kind = No_Error, "evaluate " & Row (1));
            for I in Got'Range loop
               Assert (Holds (Got (I), Want (I).Lo), "value of " & Row (1));
            end loop;
            Rows := Rows + 1;
         end;
      end loop;
      Assert (Rows >= 10, "too few rows");
   end Check_Hand_Table;

   procedure Check_Bracketings (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Bracketings (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  Given n from 1 to 8, when the words are walked from the right to
      --  the left bracketing, then there are Catalan (n-1) of them, each one
      --  is valid and the last one is the left bracketing.
      use type Interfaces.Unsigned_64;
      Cat : constant array (1 .. 8) of Interfaces.Unsigned_64 :=
        [1, 1, 2, 5, 14, 42, 132, 429];
   begin
      for N in 1 .. 8 loop
         declare
            Word, Left, Bal : Step_Array (0 .. 2 * N - 2);
            Len, Stack      : Natural;
            Seen            : Interfaces.Unsigned_64 := 1;
            Changed         : Boolean := True;
            Total           : Interfaces.Unsigned_64;
            Ok              : Boolean;
            E               : Error;
         begin
            Right_Bracketing (N, Word, Len, E);
            Assert (E.Kind = No_Error and then Len = 2 * N - 1, "right");
            Left_Bracketing (N, Left, Len, E);
            Assert (E.Kind = No_Error, "left");
            Balanced_Bracketing (N, Bal, Len, E);
            Check_Expression (Bal, N, Stack, E);
            Assert (E.Kind = No_Error, "balanced is valid");
            Bracketing_Count (N, Total, Ok);
            Assert (Ok and then Total = Cat (N), "count");
            loop
               Next_Bracketing (Word, Changed, E);
               Assert (E.Kind = No_Error, "next");
               exit when not Changed;
               Seen := Seen + 1;
               Check_Expression (Word, N, Stack, E);
               Assert (E.Kind = No_Error, "word is valid");
            end loop;
            Assert (Seen = Cat (N), "walk length");
            Assert (Word = Left, "walk ends at the left bracketing");
         end;
      end loop;
      declare
         Total : Interfaces.Unsigned_64;
         Ok    : Boolean;
      begin
         Bracketing_Count (0, Total, Ok);
         Assert (not Ok, "count of 0");
         Bracketing_Count (100, Total, Ok);
         Assert (not Ok, "count overflow");
      end;
      --  Given N factors, when the length is asked, then it is 2N-1; N = 0
      --  is Invalid_Input.
      declare
         Len : Natural;
         E   : Error;
      begin
         Bracketing_Length (5, Len, E);
         Assert (E.Kind = No_Error and then Len = 9, "length of 5");
         Bracketing_Length (0, Len, E);
         Assert (E.Kind = Invalid_Input, "length of 0");
      end;
      --  Given a point interval, when inverted, then it holds the inverse; an
      --  interval with 0 in the norm is No_Value.
      declare
         Ok_In  : constant Bounds_Array (0 .. 1) := [(2.0, 2.0), (0.0, 0.0)];
         Bad_In : constant Bounds_Array (0 .. 1) := [(-1.0, 1.0), (0.0, 0.0)];
         Got    : Bounds_Array (0 .. 1);
         E      : Error;
      begin
         I64.Interval_Inverse (Complex, Ok_In, Got, E);
         Assert
           (E.Kind = No_Error and then Holds (Got (0), 0.5), "inverse of 2");
         I64.Interval_Inverse (Complex, Bad_In, Got, E);
         Assert (E.Kind = No_Value, "inverse of a norm that holds 0");
      end;
   end Check_Bracketings;

   procedure Check_Octonion_Ops (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Octonion_Ops (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      --  Given octonion intervals, when the conjugate, associator and
      --  all-orders product are taken, then they hold the point values.
      function Pt (V : C64.Element) return Bounds_Array;
      function Pt (V : C64.Element) return Bounds_Array is
         R : Bounds_Array (0 .. 7);
      begin
         for I in R'Range loop
            R (I) := (V (I), V (I));
         end loop;
         return R;
      end Pt;
      PA           : constant C64.Element (0 .. 7) :=
        [1.0, 2.0, -1.0, 0.0, 3.0, 1.0, -2.0, 1.0];
      PB           : constant C64.Element (0 .. 7) :=
        [0.0, 1.0, 2.0, -1.0, 1.0, 1.0, 0.0, 2.0];
      PC           : constant C64.Element (0 .. 7) :=
        [2.0, -1.0, 1.0, 1.0, 0.0, -2.0, 1.0, 1.0];
      AB, BC, L, R : C64.Element (0 .. 7);
      Cj, As, All1 : Bounds_Array (0 .. 7);
      One          : Bounds_Array (0 .. 7);
      E            : Error;
   begin
      C64.Mul (Octonion, PA, PB, AB, E);
      C64.Mul (Octonion, AB, PC, L, E);
      C64.Mul (Octonion, PB, PC, BC, E);
      C64.Mul (Octonion, PA, BC, R, E);
      I64.Interval_Conj (Octonion, Pt (PA), Cj, E);
      Assert
        (E.Kind = No_Error
         and then Cj (0) = (1.0, 1.0)
         and then Cj (1) = (-2.0, -2.0),
         "conj");
      I64.Interval_Associator (Octonion, Pt (PA), Pt (PB), Pt (PC), As, E);
      Assert (E.Kind = No_Error, "associator error");
      for I in 0 .. 7 loop
         Assert (Holds (As (I), L (I) - R (I)), "associator value");
      end loop;
      I64.Interval_Product_All_Orders
        (Octonion, 3, Pt (PA) & Pt (PB) & Pt (PC), All1, E);
      Assert (E.Kind = No_Error, "all orders error");
      for I in 0 .. 7 loop
         Assert
           (Holds (All1 (I), L (I)) and then Holds (All1 (I), R (I)),
            "all orders value");
      end loop;
      I64.Interval_Product_All_Orders (Octonion, 1, Pt (PA), One, E);
      Assert (E.Kind = No_Error and then One (2) = (-1.0, -1.0), "one factor");
   end Check_Octonion_Ops;

   procedure Check_Bracket_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Bracket_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      --  Given a wrong length, no factor or a bad expression, then
      --  Invalid_Input comes back; an inverse across 0 gives No_Value.
      Good  : constant Bounds_Array (0 .. 1) := [(1.0, 1.0), (0.0, 0.0)];
      Item  : Bounds_Array (0 .. 1);
      Word  : Step_Array (0 .. 2);
      Len   : Natural;
      Stack : Natural;
      Total : Interfaces.Unsigned_64;
      Ok    : Boolean;
      Moved : Boolean;
      E     : Error;
   begin
      I64.Interval_Conj (Complex, Good (0 .. 0), Item, E);
      Assert (E.Kind = Invalid_Input, "conj length");
      I64.Interval_Associator (Complex, Good, Good, Good (0 .. 0), Item, E);
      Assert (E.Kind = Invalid_Input, "associator length");
      I64.Interval_Product_All_Orders (Complex, 0, Good (1 .. 0), Item, E);
      Assert (E.Kind = Invalid_Input, "no factor");
      I64.Interval_Evaluate
        (Complex, [(Input, 0), (Mul, 0)], 1, Good, Item, E);
      Assert (E.Kind = Invalid_Input, "bad expression");
      I64.Interval_Evaluate
        (Complex,
         [(Input, 0), (Inv, 0)],
         1,
         [(-1.0, 1.0), (0.0, 0.0)],
         Item,
         E);
      Assert (E.Kind = No_Value, "inverse across zero");
      Check_Expression ([(Input, 0), (Input, 2), (Mul, 0)], 2, Stack, E);
      Assert (E.Kind = Invalid_Input, "input out of range");
      Left_Bracketing (0, Word, Len, E);
      Assert (E.Kind = Invalid_Input, "n = 0");
      Word := [(Input, 0), (Neg, 0), (Mul, 0)];
      Next_Bracketing (Word, Moved, E);
      Assert (E.Kind = Invalid_Input, "not a bracketing");
      Bracketing_Count (0, Total, Ok);
      Assert (not Ok, "count 0");
   end Check_Bracket_Errors;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Mul'Access, "interval mul");
      Register_Routine (T, Check_Norm'Access, "interval norm");
      Register_Routine (T, Check_Errors'Access, "interval errors");
      Register_Routine (T, Check_Hand_Table'Access, "expression replay");
      Register_Routine (T, Check_Bracketings'Access, "bracketings");
      Register_Routine (T, Check_Octonion_Ops'Access, "interval conj assoc");
      Register_Routine (T, Check_Bracket_Errors'Access, "bracket errors");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Interval"));
end Interval_Tests;
