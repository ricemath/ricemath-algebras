with Ricemath_Algebras.Cd;
with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Matrix with SPARK_Mode => Off is
   --  The unit does float arithmetic and uses error text access values.
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;
   package C is new Ricemath_Algebras.Cd (Real);
   subtype Element is C.Element;
   --  Row-major L[k,j]=s(k xor j,j)*a[k xor j]; units of a.
   --  Invalid_Input: a then out; No_Value: nonfinite arithmetic.
   procedure Left_Mul_Matrix
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  R[k,j]=s(j,k xor j)*a[k xor j]; same units and errors as L.
   procedure Right_Mul_Matrix
     (Sig : Signature; A : Element; O : in out Element; E : out Error);
   --  Im((0,u)(0,v)) in octonions; product units. Errors: u,v,out;
   --  No_Value on nonfinite full product arithmetic. Inputs have length 7.
   procedure Cross7 (U, V : Element; O : in out Element; E : out Error);
   --  a/=0 and b/=0 and a*b=0, exact; consistent coefficient units.
   --  Invalid_Input: a,b; No_Value: nonfinite product arithmetic.
   procedure Is_Zero_Divisor_Pair
     (Sig : Signature; A, B : Element; Result : out Boolean; E : out Error);
   type Pair is array (1 .. 6) of Integer range -1 .. 63;
   type Pair_List is array (Natural range <>) of Pair;
   --  (e_i+s*e_j)(e_k+t*e_l)=0; dimensionless, no errors.
   --  Enumerate i,j,s,k,l,t, signs +1,-1; total count and available prefix.
   procedure Two_Term_Zero_Divisors
     (Sig : Signature; O : in out Pair_List; Count : out Natural);
end Ricemath_Algebras.Matrix;
