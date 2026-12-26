with Ricemath_Algebras.Errors;

--  Products of elements with N = 2**k parts, k from 1 to 12, in about
--  N log N operations. Port of the Rust module `large`
--  (docs/expansion/large-dimension-fast-product.md). The coefficients are
--  floats; a gamma list holds k values, each -1 or +1, level 1 first.
--  Invalid_Input: gammas, a, b, out, work in the order of the checks.
--  No_Value: an overflow or a nonfinite float result.

generic
   type Real is digits <>;
package Ricemath_Algebras.Large with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses access values.
is
   use Ricemath_Algebras.Errors;

   type Element is array (Natural range <>) of Real;
   type Gamma_List is array (Positive range <>) of Integer;
   type Count is range 0 .. 2**62;

   --  Number of work values for N parts; 0 when N is not a power of 2 from
   --  2 to 4096. Dimensionless; no errors.
   function Work_Len (N : Natural) return Natural;

   --  Item = a b. Direct sum for N <= 4, else the fast method. Work holds at
   --  least Work_Len (N) values and is overwritten.
   procedure Mul
     (Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Work   : in out Element;
      Err    : out Error);

   --  Item = a b, always by the fast method.
   procedure Mul_Fast
     (Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Work   : in out Element;
      Err    : out Error);

   --  Item = a b by the direct sum over the N * N pairs; needs no work.
   procedure Mul_Direct
     (Gammas : Gamma_List;
      A, B   : Element;
      Item   : in out Element;
      Err    : out Error);

   --  a* = (a_0, -a_1, ...).
   procedure Conj
     (Gammas : Gamma_List;
      A      : Element;
      Item   : in out Element;
      Err    : out Error);

   --  N(a) = sum w_i a_i**2, ascending i; squared coefficient units.
   procedure Norm
     (Gammas : Gamma_List; A : Element; Result : out Real; Err : out Error);

   --  Number of coefficient multiplications of Mul_Fast.
   procedure Fast_Multiplication_Count
     (Gammas : Gamma_List; Result : out Count; Err : out Error);

   --  Number of coefficient multiplications of Mul.
   procedure Multiplication_Count
     (Gammas : Gamma_List; Result : out Count; Err : out Error);
end Ricemath_Algebras.Large;
