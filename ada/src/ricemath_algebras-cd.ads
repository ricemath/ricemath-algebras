with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Cd with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses access values.
is
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;
   type Element is array (Natural range <>) of Real;
   --  Check length and finite coefficients for a named input; no arithmetic.
   function Check (Sig : Signature; Name : Text; A : Element) return Error;
   --  e_i e_j = S e_K, K = I xor J. Units: dimensionless.
   --  Invalid_Input checks i, then j, against the signature dimension.
   procedure Basis_Product
     (Sig  : Signature;
      I, J : Integer;
      S    : out Integer;
      K    : out Natural;
      Err  : out Error);
   --  Basis sign S in {-1,0,1}; dimensionless; I,J below Dim; no errors.
   function Sign (Sig : Signature; I, J : Natural) return Integer;
   --  w_i = product(-gamma_k) over set bits; dimensionless; no errors.
   function Weight (Sig : Signature; I : Natural) return Integer;
   --  Item_(i xor j) += s(i,j) A_i B_j, i then j; coefficient products.
   --  Invalid_Input: a,b,out in order; No_Value: nonfinite products or sums.
   procedure Mul
     (Sig : Signature; A, B : Element; Item : in out Element; Err : out Error);
   --  a* = (a_0,-a_1,...); coefficient units. Invalid_Input checks a,out.
   procedure Conj
     (Sig : Signature; A : Element; Item : in out Element; Err : out Error);
   --  N(a) = sum w_i a_i^2, ascending i; zero weights skip squaring.
   --  Squared coefficient units. Invalid_Input checks a; No_Value on overflow.
   procedure Norm
     (Sig : Signature; A : Element; Result : out Real; Err : out Error);
end Ricemath_Algebras.Cd;
