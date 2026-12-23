package body Ricemath_Algebras.Exact
  with
    SPARK_Mode => Off
    --  The body has the same mode as its spec.
is

   use type Errors.Error_Kind;

   Zero_Den : aliased constant String := "must be nonzero";
   Den_Name : aliased constant String := "denominator";
   Zero_Inv : aliased constant String := "zero has no reciprocal";

   Max : constant Big_Integer := 2 ** 127 - 1;
   Min : constant Big_Integer := -(2 ** 127);

   function Fits (X : Big_Integer) return Boolean
   is (X >= Min and then X <= Max);

   procedure Build
     (N, D : Big_Integer; Value : out Ratio; Error : out Errors.Error);

   procedure Raise_On (E : Errors.Error);

   procedure Build
     (N, D  : Big_Integer;
      Value : out Ratio;
      Error : out Errors.Error)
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

   procedure Inverse
     (R : Ratio; Value : out Ratio; Error : out Errors.Error) is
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

end Ricemath_Algebras.Exact;
