with Interfaces;
with Ricemath_Algebras.Cd;

package body Ricemath_Algebras.Exact_Division is
   use type Exact.Ratio;
   use type Interfaces.Unsigned_32;
   package Signs is new Ricemath_Algebras.Cd (Long_Float);

   Name_A      : aliased constant String := "a";
   Name_B      : aliased constant String := "b";
   Name_C      : aliased constant String := "c";
   Name_O      : aliased constant String := "out";
   Name_V      : aliased constant String := "v";
   Length_Text : aliased constant String := "the length is not the dimension";
   Sixteen     : aliased constant String := "the length must be 16";
   Norm_Text   : aliased constant String := "the norm is zero";

   function Check_Length
     (Sig : Signature; Name : Text; A : Element) return Error
   is (if A'Length /= Dim (Sig)
       then Invalid (Name, Length_Text'Access)
       else (Kind => No_Error));

   --  Operations on fractions that keep the first error in E.
   procedure Add (X, Y : Exact.Ratio; R : out Exact.Ratio; E : in out Error);
   procedure Sub (X, Y : Exact.Ratio; R : out Exact.Ratio; E : in out Error);
   procedure Mul (X, Y : Exact.Ratio; R : out Exact.Ratio; E : in out Error);

   procedure Add (X, Y : Exact.Ratio; R : out Exact.Ratio; E : in out Error) is
      F   : Error;
      Tmp : Exact.Ratio := Exact.Zero;
   begin
      if E.Kind = No_Error then
         Exact.Checked_Add (X, Y, Tmp, F);
         E := F;
      end if;
      R := Tmp;
   end Add;

   procedure Sub (X, Y : Exact.Ratio; R : out Exact.Ratio; E : in out Error) is
      F   : Error;
      Tmp : Exact.Ratio := Exact.Zero;
   begin
      if E.Kind = No_Error then
         Exact.Checked_Sub (X, Y, Tmp, F);
         E := F;
      end if;
      R := Tmp;
   end Sub;

   procedure Mul (X, Y : Exact.Ratio; R : out Exact.Ratio; E : in out Error) is
      F   : Error;
      Tmp : Exact.Ratio := Exact.Zero;
   begin
      if E.Kind = No_Error then
         Exact.Checked_Mul (X, Y, Tmp, F);
         E := F;
      end if;
      R := Tmp;
   end Mul;

   procedure Product
     (Sig : Signature; A, B : Element; Item : out Element; E : in out Error);
   procedure Norm_Of
     (Sig : Signature; A : Element; R : out Exact.Ratio; E : in out Error);
   procedure Quartic
     (V : Element; N : out Exact.Ratio; D : out Exact.Ratio; E : in out Error);

   --  Item (i xor j) += s(i,j) a_i b_j, i then j.
   procedure Product
     (Sig : Signature; A, B : Element; Item : out Element; E : in out Error)
   is
      N : constant Natural := Dim (Sig);
      T : Exact.Ratio;
   begin
      Item := [others => Exact.Zero];
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            declare
               S : constant Integer := Signs.Sign (Sig, I, J);
               K : constant Natural :=
                 Natural
                   (Interfaces.Unsigned_32 (I) xor Interfaces.Unsigned_32 (J));
            begin
               if S /= 0 then
                  Mul (A (A'First + I), B (B'First + J), T, E);
                  if S < 0 then
                     Sub (Item (Item'First + K), T, T, E);
                  else
                     Add (Item (Item'First + K), T, T, E);
                  end if;
                  Item (Item'First + K) := T;
               end if;
            end;
         end loop;
      end loop;
   end Product;

   procedure Associator_Exact
     (Sig     : Signature;
      A, B, C : Element;
      O       : in out Element;
      E       : out Error)
   is
      N            : constant Natural := Dim (Sig);
      AB, BC, L, R : Element (0 .. N - 1);
   begin
      E := Check_Length (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Length (Sig, Name_B'Access, B);
      end if;
      if E.Kind = No_Error then
         E := Check_Length (Sig, Name_C'Access, C);
      end if;
      if E.Kind = No_Error then
         E := Check_Length (Sig, Name_O'Access, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      Product (Sig, A, B, AB, E);
      Product (Sig, AB, C, L, E);
      Product (Sig, B, C, BC, E);
      Product (Sig, A, BC, R, E);
      for I in 0 .. N - 1 loop
         Sub (L (I), R (I), O (O'First + I), E);
      end loop;
   end Associator_Exact;

   --  The norm of a, sum of w_i a_i^2.
   procedure Norm_Of
     (Sig : Signature; A : Element; R : out Exact.Ratio; E : in out Error)
   is
      T : Exact.Ratio;
   begin
      R := Exact.Zero;
      for I in 0 .. Dim (Sig) - 1 loop
         declare
            W : constant Integer := Signs.Weight (Sig, I);
         begin
            if W /= 0 then
               Mul (A (A'First + I), A (A'First + I), T, E);
               if W < 0 then
                  Sub (R, T, R, E);
               else
                  Add (R, T, R, E);
               end if;
            end if;
         end;
      end loop;
   end Norm_Of;

   procedure Inverse_Exact
     (Sig : Signature; A : Element; O : in out Element; E : out Error)
   is
      N : Exact.Ratio;
      V : Exact.Ratio;
   begin
      E := Check_Length (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Length (Sig, Name_O'Access, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      Norm_Of (Sig, A, N, E);
      if E.Kind /= No_Error then
         return;
      elsif N = Exact.Zero then
         E := No_Value_Error (Norm_Text'Access);
         return;
      end if;
      for I in 0 .. Dim (Sig) - 1 loop
         Exact.Checked_Div (A (A'First + I), N, V, E);
         if E.Kind /= No_Error then
            return;
         end if;
         if I > 0 then
            V := -V;
         end if;
         O (O'First + I) := V;
      end loop;
   end Inverse_Exact;

   procedure Quotient
     (Sig  : Signature;
      A, B : Element;
      Left : Boolean;
      O    : in out Element;
      E    : out Error);
   procedure Quotient
     (Sig  : Signature;
      A, B : Element;
      Left : Boolean;
      O    : in out Element;
      E    : out Error)
   is
      Inv : Element (0 .. Dim (Sig) - 1) := [others => Exact.Zero];
      R   : Element (0 .. Dim (Sig) - 1);
   begin
      E := Check_Length (Sig, Name_A'Access, A);
      if E.Kind = No_Error then
         E := Check_Length (Sig, Name_B'Access, B);
      end if;
      if E.Kind = No_Error then
         E := Check_Length (Sig, Name_O'Access, O);
      end if;
      if E.Kind /= No_Error then
         return;
      end if;
      Inverse_Exact (Sig, B, Inv, E);
      if E.Kind /= No_Error then
         return;
      end if;
      if Left then
         Product (Sig, Inv, A, R, E);
      else
         Product (Sig, A, Inv, R, E);
      end if;
      if E.Kind = No_Error then
         O := R;
      end if;
   end Quotient;

   procedure Div_Right_Exact
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error) is
   begin
      Quotient (Sig, A, B, False, O, E);
   end Div_Right_Exact;

   procedure Div_Left_Exact
     (Sig : Signature; A, B : Element; O : in out Element; E : out Error) is
   begin
      Quotient (Sig, A, B, True, O, E);
   end Div_Left_Exact;

   procedure Quartic
     (V : Element; N : out Exact.Ratio; D : out Exact.Ratio; E : in out Error)
   is
      AA, BB, AB, XX, YY, T, T2 : Exact.Ratio := Exact.Zero;
   begin
      N := Exact.Zero;
      for I in 0 .. 7 loop
         declare
            X : constant Exact.Ratio := V (V'First + I);
            Y : constant Exact.Ratio := V (V'First + I + 8);
         begin
            Mul (X, X, XX, E);
            Mul (Y, Y, YY, E);
            Add (N, XX, N, E);
            Add (N, YY, N, E);
            if I > 0 then
               Add (AA, XX, AA, E);
               Add (BB, YY, BB, E);
               Mul (X, Y, T, E);
               Add (AB, T, AB, E);
            end if;
         end;
      end loop;
      Mul (AA, BB, T, E);
      Mul (AB, AB, T2, E);
      Sub (T, T2, T, E);
      Add (T, T, T2, E);
      Add (T2, T2, T2, E);
      Mul (N, N, T, E);
      Sub (T, T2, D, E);
   end Quartic;

   procedure Zero_Divisor_Quartic
     (V : Element; Value : out Exact.Ratio; E : out Error)
   is
      N : Exact.Ratio;
   begin
      Value := Exact.Zero;
      E := (if V'Length /= 16
            then Invalid (Name_V'Access, Sixteen'Access)
            else (Kind => No_Error));
      if E.Kind = No_Error then
         Quartic (V, N, Value, E);
      end if;
   end Zero_Divisor_Quartic;

   procedure Left_Determinant
     (V : Element; Value : out Exact.Ratio; E : out Error)
   is
      N, N2, N4, D, D2 : Exact.Ratio := Exact.Zero;
   begin
      Value := Exact.Zero;
      E := (if V'Length /= 16
            then Invalid (Name_V'Access, Sixteen'Access)
            else (Kind => No_Error));
      if E.Kind /= No_Error then
         return;
      end if;
      for I in 0 .. 15 loop
         Mul (V (V'First + I), V (V'First + I), D, E);
         Add (N, D, N, E);
      end loop;
      Mul (N, N, N2, E);
      Mul (N2, N2, N4, E);
      Quartic (V, D2, D, E);
      Mul (D, D, D2, E);
      Mul (N4, D2, Value, E);
   end Left_Determinant;

end Ricemath_Algebras.Exact_Division;
