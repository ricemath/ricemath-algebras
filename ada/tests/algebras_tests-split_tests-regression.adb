with Ada.Numerics.Generic_Elementary_Functions;

separate (Algebras_Tests.Split_Tests)
procedure Regression is
   package R is new Replay (Real);
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Eps : constant Real := Real'Model_Epsilon;
   Nan : constant Real := Real (Fixture.Parse_Float ("nan"));
   Inf : constant Real := Real (Fixture.Parse_Float ("inf"));
   type Pairs is array (Positive range <>) of SC.Pair;

   procedure Close (Got, Want, Scale : Real; Label_Text : String);
   procedure Close (Got, Want, Scale : Real; Label_Text : String) is
   begin
      Assert
        (R.Accepts (Got, Long_Float (Want), 64.0, Long_Float (Scale)),
         Label_Text);
   end Close;

   procedure Null_Identities;
   procedure Null_Identities is
      Large_C64     : constant Long_Float :=
        (if Real'Digits = Float'Digits then 1.0E18 else 1.0E100);
      Small_C64     : constant Long_Float :=
        (if Real'Digits = Float'Digits then 1.0E-18 else 1.0E-100);
      Cases         : constant Pairs :=
        [[0.0, 0.0],
         [3.25, -7.5],
         [-1.0, 1.0],
         [2.0, 2.0],
         [Real (Large_C64), -2.0 * Real (Large_C64)],
         [Real (Small_C64), 2.0 * Real (Small_C64)]];
      A, B, Product : C.Element (0 .. 1);
      E             : Error;
      N, NA, NB     : SC.Result;
   begin
      --  Given null coordinates, their inverse recovers each coefficient.
      for Z of Cases loop
         N := SC.To_Null_Basis (Z);
         N := SC.From_Null_Basis (N.Item);
         Assert (N.Err.Kind = No_Error, "null round trip succeeds");
         for I in Z'Range loop
            Close (N.Item (I), Z (I), abs Z (1) + abs Z (2), "null inverse");
         end loop;
      end loop;
      --  Given two elements, null coordinates multiply component by component.
      for Seed in -7 .. 7 loop
         A := [Real (Seed), Real (4 - Seed)];
         B := [Real (5 - Seed), Real (Seed - 2)];
         C.Mul (Ricemath_Algebras.Signatures.Split_Complex, A, B, Product, E);
         Assert (E.Kind = No_Error, "split product");
         NA := SC.To_Null_Basis ([A (0), A (1)]);
         NB := SC.To_Null_Basis ([B (0), B (1)]);
         N := SC.To_Null_Basis ([Product (0), Product (1)]);
         Assert (N.Err.Kind = No_Error, "product in null basis");
         for I in N.Item'Range loop
            Close
              (N.Item (I),
               NA.Item (I) * NB.Item (I),
               abs N.Item (I),
               "null product");
         end loop;
      end loop;
   end Null_Identities;

   procedure Polar_Identities;
   procedure Polar_Identities is
      Cases                : constant Pairs :=
        [[1.0, 0.0],
         [2.0, 1.0],
         [2.0, -1.0],
         [0.5, 0.125],
         [10.0, -9.0],
         [1.0, 1.0 - 8.0 * Eps]];
      Polar, Back          : SC.Result;
      Dr, Dp, F, Df, Bound : Real;
   begin
      --  The quotient can round to -1 although the input is in the sector.
      Assert
        (SC.Split_Polar ([1.0 + Eps, -1.0]).Err.Kind = No_Value,
         "rounded logarithm endpoint is an error value");
      --  Given the right sector, polar conversion and its inverse agree.
      for Z of Cases loop
         Polar := SC.Split_Polar (Z);
         Assert (Polar.Err.Kind = No_Error, "polar succeeds");
         Back := SC.Split_From_Polar (Polar.Item (1), Polar.Item (2));
         Assert (Back.Err.Kind = No_Error, "polar inverse succeeds");
         Dr := 16.0 * Eps * abs Polar.Item (1);
         Dp := 16.0 * Eps * abs Polar.Item (2);
         for I in Z'Range loop
            F :=
              (if I = 1
               then M.Cosh (Polar.Item (2))
               else M.Sinh (Polar.Item (2)));
            Df :=
              (if I = 1
               then M.Sinh (Polar.Item (2))
               else M.Cosh (Polar.Item (2)));
            Bound :=
              (abs F
               * Dr
               + abs (Polar.Item (1) * Df) * Dp
               + 16.0 * Eps * abs Z (I))
              * (1.0 + 16.0 * Eps * (1.0 + abs Polar.Item (2)));
            Assert (abs (Back.Item (I) - Z (I)) <= Bound, "polar inverse");
         end loop;
      end loop;
   end Polar_Identities;

   function Element (Seed : Integer) return SQ.Quad;
   function Element (Seed : Integer) return SQ.Quad
   is ([Real (Seed - 4),
        Real (Seed rem 3 - 1),
        Real (5 - Seed),
        Real (Seed rem 5 - 2)]);

   procedure Matrix_Identities;
   procedure Matrix_Identities is
      Q, Other, A, B, Want : SQ.Quad;
      Product              : C.Element (0 .. 3);
      E                    : Error;
      Norm                 : Real;
      Got, Back            : SQ.Result;
   begin
      --  Given split quaternions, their matrices preserve product and norm.
      for Seed in 0 .. 9 loop
         Q := Element (Seed);
         Other := Element (9 - Seed);
         C.Mul
           (Ricemath_Algebras.Signatures.Split_Quaternion,
            C.Element (Q),
            C.Element (Other),
            Product,
            E);
         Assert (E.Kind = No_Error, "quaternion product");
         A := SQ.To_Matrix (Q).Item;
         B := SQ.To_Matrix (Other).Item;
         Want :=
           [A (1) * B (1) + A (2) * B (3),
            A (1) * B (2) + A (2) * B (4),
            A (3) * B (1) + A (4) * B (3),
            A (3) * B (2) + A (4) * B (4)];
         Got := SQ.To_Matrix (SQ.Quad (Product));
         Back := SQ.From_Matrix (A);
         Assert
           (Got.Err.Kind = No_Error and then Back.Err.Kind = No_Error,
            "matrix conversions succeed");
         for I in Q'Range loop
            Close (Got.Item (I), Want (I), abs Want (I), "matrix product");
            Assert (R.Same_Bits (Back.Item (I), Q (I)), "matrix inverse");
         end loop;
         C.Norm
           (Ricemath_Algebras.Signatures.Split_Quaternion,
            C.Element (Q),
            Norm,
            E);
         Assert (E.Kind = No_Error, "norm succeeds");
         Close
           (A (1) * A (4) - A (2) * A (3),
            Norm,
            abs Norm,
            "determinant is norm");
      end loop;
      Got := SQ.To_Matrix (SQ.Quad'[1.0, 0.0, 0.0, 0.0]);
      Want := [1.0, 0.0, 0.0, 1.0];
      for I in Want'Range loop
         Close (Got.Item (I), Want (I), 1.0, "matrix identity");
      end loop;
      Assert
        (SQ.Kind (SQ.Quad'[7.0, 0.0, 0.0, 0.0]).Class = 0,
         "kind ignores the real coefficient");
      Assert (SQ.Kind (SQ.Quad'[0.0, 1.0, 0.0, 0.0]).Class = 1, "elliptic");
      Assert (SQ.Kind (SQ.Quad'[0.0, 1.0, 1.0, 0.0]).Class = 0, "parabolic");
      Assert (SQ.Kind (SQ.Quad'[0.0, 0.0, 1.0, 0.0]).Class = -1, "hyperbolic");
   end Matrix_Identities;

   procedure Invalid_Inputs;
   procedure Invalid_Inputs is
      Bad_Values : constant array (1 .. 3) of Real := [Nan, Inf, -Inf];
      Q          : SQ.Quad;
      Z          : SC.Pair;
      E          : Error;
   begin
      --  Given any nonfinite coefficient, validation precedes arithmetic.
      for Bad_Value of Bad_Values loop
         for I in Q'Range loop
            Q := [others => Real'Last];
            Q (I) := Bad_Value;
            E := SQ.To_Matrix (Q).Err;
            Assert (Err_Ok ("InvalidInput:q", E), "matrix input q");
            E := SQ.From_Matrix (Q).Err;
            Assert (Err_Ok ("InvalidInput:m", E), "matrix input m");
            E := SQ.Kind (Q).Err;
            Assert (Err_Ok ("InvalidInput:q", E), "kind input q");
         end loop;
         for I in Z'Range loop
            Z := [others => Real'Last];
            Z (I) := Bad_Value;
            Assert
              (Err_Ok ("InvalidInput:z", SC.Split_Polar (Z).Err),
               "polar validation");
            Assert
              (Err_Ok ("InvalidInput:z", SC.To_Null_Basis (Z).Err),
               "null validation");
            Assert
              (Err_Ok ("InvalidInput:p", SC.From_Null_Basis (Z).Err),
               "inverse null validation");
         end loop;
         Assert
           (Err_Ok
              ("InvalidInput:rho", SC.Split_From_Polar (Bad_Value, Nan).Err),
            "rho checked before phi");
      end loop;
      Assert
        (Err_Ok ("InvalidInput:phi", SC.Split_From_Polar (1.0, Nan).Err),
         "phi validation");
      Assert
        (SC.From_Null_Basis ([Real'Last, Real'Last]).Err.Kind = No_Value,
         "null intermediate overflow");
      Assert
        (SQ.From_Matrix ([Real'Last, 0.0, 0.0, Real'Last]).Err.Kind = No_Value,
         "matrix intermediate overflow");
      Assert
        (SQ.Kind (SQ.Quad'[0.0, Real'Last, Real'Last, 0.0]).Err.Kind
         = No_Value,
         "kind intermediate overflow");
   end Invalid_Inputs;

   procedure Function_Identity (Z : SC.Pair; Root : SC.Result; Name : String);
   procedure Function_Identity (Z : SC.Pair; Root : SC.Result; Name : String)
   is
      Sg            : constant Signature :=
        Ricemath_Algebras.Signatures.Split_Complex;
      Y             : SC.Result := Root;
      Square, Other : C.Element (0 .. 1);
      Want          : SC.Pair := Z;
      Scale         : Real := abs Z (1) + abs Z (2);
      E             : Error;
   begin
      C.Mul (Sg, C.Element (Y.Item), C.Element (Y.Item), Square, E);
      Assert (E.Kind = No_Error, "square succeeds");
      if Name /= "split_sqrt" then
         Y := SC.Split_Sin (Z);
         C.Mul (Sg, C.Element (Y.Item), C.Element (Y.Item), Square, E);
         Assert (E.Kind = No_Error, "sine square succeeds");
         Y := SC.Split_Cos (Z);
         C.Mul (Sg, C.Element (Y.Item), C.Element (Y.Item), Other, E);
         Assert (E.Kind = No_Error, "cosine square succeeds");
         Square := [Square (0) + Other (0), Square (1) + Other (1)];
         Want := [1.0, 0.0];
         Scale := 1.0;
      end if;
      for I in Want'Range loop
         Close (Square (I - 1), Want (I), Scale, "function identity");
      end loop;
      if abs Z (1) <= 4.0 and then abs Z (2) <= 4.0 then
         Y := SC.To_Null_Basis (SC.Split_Sin (Z).Item);
         Assert (Y.Err.Kind = No_Error, "sine in null basis");
         Close (Y.Item (1), M.Sin (Z (1) + Z (2)), 1.0, "null sine plus");
         Close (Y.Item (2), M.Sin (Z (1) - Z (2)), 1.0, "null sine minus");
      end if;
   end Function_Identity;

   procedure Function_Rows;
   procedure Function_Rows is
      Suffix : constant String :=
        (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
      Table  : constant Fixture.Table :=
        Fixture.Read ("tests/data/split_functions" & Suffix);
      Z      : SC.Pair;
      Y      : SC.Result;
      function Num (S : String; I : Positive) return Long_Float
      is (Fixture.Parse_Float (Fixture.Split (S, ';') (I)));
   begin
      Assert (Natural (Table.Rows.Length) = 28, "split function row count");
      for Row of Table.Rows loop
         Z := [Real (Num (Row (4), 1)), Real (Num (Row (4), 2))];
         Y :=
           (if Row (1) = "split_sqrt"
            then SC.Split_Sqrt (Z)
            elsif Row (1) = "split_sin"
            then SC.Split_Sin (Z)
            else SC.Split_Cos (Z));
         if Row (5) /= "-" then
            Assert (Err_Ok (Row (5), Y.Err), Row (1) & Row (2) & " error");
         else
            Assert (Y.Err.Kind = No_Error, Row (1) & Row (2) & " success");
            for I in Z'Range loop
               Assert
                 (R.Accepts
                    (Y.Item (I),
                     Num (Row (6), I),
                     Num (Row (8), 1),
                     Num (Row (7), I)),
                  Row (1) & Row (2) & " oracle");
               Assert
                 (R.Within
                    (abs (Long_Float (Y.Item (I)) - Num (Row (9), I)),
                     R.Bound_Of (Num (Row (8), 1), Num (Row (7), I))
                     + abs (Num (Row (9), I) - Num (Row (6), I))),
                  Row (1) & Row (2) & " route X");
            end loop;
            Function_Identity (Z, Y, Row (1));
         end if;
      end loop;
   end Function_Rows;
begin
   Null_Identities;
   Polar_Identities;
   Matrix_Identities;
   Invalid_Inputs;
   Function_Rows;
end Regression;
