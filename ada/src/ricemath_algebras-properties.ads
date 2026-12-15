with Ricemath_Algebras.Signatures;

package Ricemath_Algebras.Properties
  with SPARK_Mode => Off
is
   --  The unit uses an instance of a unit with float arithmetic.
   use Ricemath_Algebras.Signatures;
   --  Exact integer sign arithmetic on the basis; no units, no errors.
   --  Each identity holds for all elements when it holds on the basis.
   --  Cost: n^3 sign pairs for n = Dim (Sg); a return at the first failure.

   --  x y = y x: s(i,j) = s(j,i) for all i, j.
   function Is_Commutative (Sg : Signature) return Boolean;
   --  (x y) z = x (y z): A(i,j,k) = 0, A = s(i,j)s(i^j,k) - s(j,k)s(i,j^k).
   function Is_Associative (Sg : Signature) return Boolean;
   --  A(i,j,k)+A(j,i,k) = 0 and A(k,i,j)+A(k,j,i) = 0 (the Rust test
   --  fails only when both sums are nonzero; the same rule is kept).
   function Is_Alternative (Sg : Signature) return Boolean;
   --  (x y) x = x (y x): A(i,j,k) + A(k,j,i) = 0 for all i, j, k.
   function Is_Flexible (Sg : Signature) return Boolean;
   --  N(x y) = N(x) N(y): w(i^j) s(i,j)^2 = w(i) w(j), and the cross terms
   --  w(i^j) s(i,j) s(i2,j2) + w(i^j2) s(i,j2) s(i2,j) = 0.
   function Is_Composition (Sg : Signature) return Boolean;
end Ricemath_Algebras.Properties;
