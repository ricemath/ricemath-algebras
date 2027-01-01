package body Ricemath_Algebras.Exact
  with
    SPARK_Mode => Off
    --  The body has the same mode as its spec.
is

   use type Errors.Error_Kind;

   Zero_Den : aliased constant String := "must be nonzero";
   Den_Name : aliased constant String := "denominator";
   Zero_Inv : aliased constant String := "zero has no reciprocal";

   Name_X     : aliased constant String := "x";
   Name_Y     : aliased constant String := "y";
   Bad_Number : aliased constant String := "not a decimal integer";
   Bad_Den    : aliased constant String := "denominator must be positive";
   Zero_Div   : aliased constant String := "the divisor is zero";

   Max : constant Big_Integer := 2**127 - 1;
   Min : constant Big_Integer := -(2**127);

   function Fits (X : Big_Integer) return Boolean
   is (X >= Min and then X <= Max);

   procedure Build
     (N, D : Big_Integer; Value : out Ratio; Error : out Errors.Error);

   procedure Raise_On (E : Errors.Error);

   procedure Build
     (N, D : Big_Integer; Value : out Ratio; Error : out Errors.Error)
   is
      Num : Big_Integer := N;
      Den : Big_Integer := D;
      G   : Big_Integer;
   begin
      Value := Zero;
      Error := (Kind => Errors.No_Error);
      if Den = To_Big_Integer (0) then
         Error := Errors.Invalid (Den_Name'Access, Zero_Den'Access);
         return;
      end if;
      if Den < To_Big_Integer (0) then
         Num := -Num;
         Den := -Den;
      end if;
      G := Greatest_Common_Divisor (Num, Den);
      Num := Num / G;
      Den := Den / G;
      if not Fits (Num) or else not Fits (Den) then
         Error := Errors.Overflow;
         return;
      end if;
      Value := (Num => Num, Den => Den);
   end Build;

   procedure New_Ratio
     (Numerator   : Big_Integer;
      Denominator : Big_Integer;
      Value       : out Ratio;
      Error       : out Errors.Error) is
   begin
      Build (Numerator, Denominator, Value, Error);
   end New_Ratio;

   function Numerator (R : Ratio) return Big_Integer
   is (R.Num);

   function Denominator (R : Ratio) return Big_Integer
   is (R.Den);

   procedure Checked_Add
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error) is
   begin
      Build (A.Num * B.Den + B.Num * A.Den, A.Den * B.Den, Value, Error);
   end Checked_Add;

   procedure Checked_Sub
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error) is
   begin
      Build (A.Num * B.Den - B.Num * A.Den, A.Den * B.Den, Value, Error);
   end Checked_Sub;

   procedure Checked_Mul
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error) is
   begin
      Build (A.Num * B.Num, A.Den * B.Den, Value, Error);
   end Checked_Mul;

   procedure Checked_Div
     (A, B : Ratio; Value : out Ratio; Error : out Errors.Error) is
   begin
      if B.Num = To_Big_Integer (0) then
         Value := Zero;
         Error := Errors.No_Value_Error (Zero_Inv'Access);
         return;
      end if;
      Build (A.Num * B.Den, A.Den * B.Num, Value, Error);
   end Checked_Div;

   procedure Inverse (R : Ratio; Value : out Ratio; Error : out Errors.Error)
   is
   begin
      Checked_Div (One, R, Value, Error);
   end Inverse;

   procedure Raise_On (E : Errors.Error) is
   begin
      if E.Kind /= Errors.No_Error then
         raise Ratio_Error with Errors.Display (E);
      end if;
   end Raise_On;

   function "+" (A, B : Ratio) return Ratio is
      V : Ratio;
      E : Errors.Error;
   begin
      Checked_Add (A, B, V, E);
      Raise_On (E);
      return V;
   end "+";

   function "-" (A, B : Ratio) return Ratio is
      V : Ratio;
      E : Errors.Error;
   begin
      Checked_Sub (A, B, V, E);
      Raise_On (E);
      return V;
   end "-";

   function "*" (A, B : Ratio) return Ratio is
      V : Ratio;
      E : Errors.Error;
   begin
      Checked_Mul (A, B, V, E);
      Raise_On (E);
      return V;
   end "*";

   function "/" (A, B : Ratio) return Ratio is
      V : Ratio;
      E : Errors.Error;
   begin
      Checked_Div (A, B, V, E);
      Raise_On (E);
      return V;
   end "/";

   function "-" (A : Ratio) return Ratio is
      V : Ratio;
      E : Errors.Error;
   begin
      Checked_Sub (Zero, A, V, E);
      Raise_On (E);
      return V;
   end "-";

   function "<" (A, B : Ratio) return Boolean
   is (A.Num * B.Den < B.Num * A.Den);

   function "<=" (A, B : Ratio) return Boolean
   is (A.Num * B.Den <= B.Num * A.Den);

   function ">" (A, B : Ratio) return Boolean
   is (B < A);

   function ">=" (A, B : Ratio) return Boolean
   is (B <= A);

   function Is_Decimal (S : String) return Boolean;
   function Is_Decimal (S : String) return Boolean is
      First : constant Natural :=
        (if S'Length > 0 and then S (S'First) in '+' | '-'
         then S'First + 1
         else S'First);
   begin
      return
        First <= S'Last
        and then (for all C of S (First .. S'Last) => C in '0' .. '9');
   end Is_Decimal;

   procedure Parse_Big
     (Text  : String;
      Name  : Errors.Text;
      Num   : out Big_Integer;
      Den   : out Big_Integer;
      Error : out Errors.Error);
   procedure Parse_Big
     (Text  : String;
      Name  : Errors.Text;
      Num   : out Big_Integer;
      Den   : out Big_Integer;
      Error : out Errors.Error)
   is
      Slash : Natural := 0;
   begin
      Num := To_Big_Integer (0);
      Den := To_Big_Integer (1);
      Error := (Kind => Errors.No_Error);
      for I in Text'Range loop
         if Text (I) = '/' then
            Slash := I;
            exit;
         end if;
      end loop;
      declare
         N_Text : constant String :=
           (if Slash = 0 then Text else Text (Text'First .. Slash - 1));
         D_Text : constant String :=
           (if Slash = 0 then "1" else Text (Slash + 1 .. Text'Last));
      begin
         if not Is_Decimal (N_Text) or else not Is_Decimal (D_Text) then
            Error := Errors.Invalid (Name, Bad_Number'Access);
            return;
         end if;
         Num :=
           From_String
             ((if N_Text (N_Text'First) = '+'
               then N_Text (N_Text'First + 1 .. N_Text'Last)
               else N_Text));
         Den :=
           From_String
             ((if D_Text (D_Text'First) = '+'
               then D_Text (D_Text'First + 1 .. D_Text'Last)
               else D_Text));
         if Den <= To_Big_Integer (0) then
            Error := Errors.Invalid (Name, Bad_Den'Access);
         end if;
      end;
   end Parse_Big;

   function Image (N : Big_Integer) return String;
   function Image (N : Big_Integer) return String is
      S : constant String := To_String (N);
   begin
      return (if S (S'First) = ' ' then S (S'First + 1 .. S'Last) else S);
   end Image;

   procedure Big_Ratio_Normalize
     (X     : String;
      Item  : out Ada.Strings.Unbounded.Unbounded_String;
      Error : out Errors.Error) is
   begin
      Big_Ratio_Quotient (X, "1", Item, Error);
   end Big_Ratio_Normalize;

   procedure Big_Ratio_Quotient
     (X, Y  : String;
      Item  : out Ada.Strings.Unbounded.Unbounded_String;
      Error : out Errors.Error)
   is
      XN, XD, YN, YD : Big_Integer;
      Num, Den, G    : Big_Integer;
   begin
      Item := Ada.Strings.Unbounded.Null_Unbounded_String;
      Parse_Big (X, Name_X'Access, XN, XD, Error);
      if Error.Kind /= Errors.No_Error then
         return;
      end if;
      Parse_Big (Y, Name_Y'Access, YN, YD, Error);
      if Error.Kind /= Errors.No_Error then
         return;
      elsif YN = To_Big_Integer (0) then
         Error := Errors.No_Value_Error (Zero_Div'Access);
         return;
      end if;
      Num := XN * YD;
      Den := XD * YN;
      if Den < To_Big_Integer (0) then
         Num := -Num;
         Den := -Den;
      end if;
      G := Greatest_Common_Divisor (Num, Den);
      if G > To_Big_Integer (1) then
         Num := Num / G;
         Den := Den / G;
      end if;
      Item :=
        Ada.Strings.Unbounded.To_Unbounded_String
          (Image (Num) & "/" & Image (Den));
   end Big_Ratio_Quotient;

end Ricemath_Algebras.Exact;
