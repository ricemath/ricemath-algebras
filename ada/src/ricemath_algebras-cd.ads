--  The core operations of every Cayley-Dickson algebra, as in src/cd.rs:
--  the product of two basis elements, the product, the conjugate and the
--  norm. An element is an array of Dim coefficients (index First + i is the
--  coefficient of e_i). Results go into a caller array: no allocation.
--  Generic over the float type. The i64 variant of the Rust code is not
--  ported here.

with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Cd
  with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses access values.
is

   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;

   type Element is array (Natural range <>) of Real;

   procedure Basis_Product
     (Sig : Signature;
      I   : Integer;
      J   : Integer;
      S   : out Integer;
      K   : out Natural;
      Err : out Error);
   --  e_i e_j = s e_k with k = i xor j and s in {-1, 0, 1} (0 only when a
   --  gamma of Sig is 0). The sign comes from the level rule of Sign.
   --  Units: dimensionless basis indices in 0 .. Dim - 1.
   --  Errors: Invalid_Input "i", then "j", for an index outside 0 .. Dim - 1.

   function Sign (Sig : Signature; I, J : Natural) return Integer;
   --  The sign of e_i e_j, for I, J below Dim (Rust: crate::cd::sign).

   function Weight (Sig : Signature; I : Natural) return Integer;
   --  The weight w_i of the norm: the product of -g_k over the set bits
   --  k - 1 of I (Rust: Signature::weight).

   procedure Mul
     (Sig : Signature;
      A   : Element;
      B   : Element;
      Item : in out Element;
      Err : out Error);
   --  Item = A B: (ab)_(i xor j) += s(i, j) a_i b_j, i outer and j inner,
   --  ascending, each product and sum checked to be finite. Units: product
   --  of the coefficient units. Item keeps its values after an error.
   --  Errors: Invalid_Input "a", "b", "out" (in this order: wrong length or
   --  a NaN or infinite coefficient; Item shorter than Dim); No_Value when
   --  a product or sum is not finite.

   procedure Conj
     (Sig : Signature;
      A   : Element;
      Item : in out Element;
      Err : out Error);
   --  Item = a*: e_0 is kept, every other coefficient changes its sign.
   --  Units: those of the coefficients.
   --  Errors: Invalid_Input "a" (length or non-finite value), then "out".

   procedure Norm
     (Sig    : Signature;
      A      : Element;
      Result : out Real;
      Err    : out Error);
   --  N(a) = a a* = sum_i w_i a_i^2, i ascending, terms with w_i /= 0 only,
   --  each operation checked. The squared modulus, in squared coefficient
   --  units; indefinite in split algebras, zero-prone when a gamma is 0.
   --  Errors: Invalid_Input "a"; No_Value when a square or sum overflows.

end Ricemath_Algebras.Cd;
