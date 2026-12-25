--  Symmetries of the octonions: derivations, automorphisms, the triple
--  construction, the exponential of a derivation and the triality maps.
--  Port of src/octonion_symmetry.rs. The package is generic over the
--  number type; the units Octonion_Symmetry_Int (64-bit integers, overflow
--  is a No_Value error) and Octonion_Symmetry_Float (Long_Float) are the
--  instances. Float-only functions (the defects, the tolerance triple and
--  the exponential) are meant for the float instance.
--  Citation: derived and tested exactly; read: none; locator: missing.

with Ricemath_Algebras.Errors;

generic
   type Num is private;
   Zero : Num;
   One  : Num;
   Two  : Num;
   with function "+" (A, B : Num) return Num is <>;
   with function "-" (A, B : Num) return Num is <>;
   with function "*" (A, B : Num) return Num is <>;
   with function "/" (A, B : Num) return Num is <>;
   with function "-" (A : Num) return Num is <>;
   with function "abs" (A : Num) return Num is <>;
   with function "<" (A, B : Num) return Boolean is <>;
   with function Valid (A : Num) return Boolean;
   --  False for a NaN or an infinity.
   with function From_Natural (K : Natural) return Num;
package Ricemath_Algebras.Octonion_Symmetry
  with
    SPARK_Mode => Off
    --  The unit uses error text access values and generic arithmetic.
is
   use Ricemath_Algebras.Errors;

   type Vector8 is array (0 .. 7) of Num;
   --  Coefficients of an octonion; units of the caller.

   type Matrix8 is array (0 .. 7, 0 .. 7) of Num;
   --  Row I, column J; the matrix acts on a column of coefficients.

   type Matrix_Triple is array (1 .. 3) of Matrix8;
   type Basis14 is array (1 .. 14) of Matrix8;
   type Vector_Triple is array (1 .. 3) of Vector8;

   --  The derivation D_{a,b} = ad[a,b] - 3 [L_a, R_b] of the octonions, as a
   --  matrix. No_Value on overflow.
   procedure Derivation_Matrix
     (A, B : Vector8; Result : out Matrix8; Err : out Error);

   --  True when M(xy) = M(x) y + x M(y) for all basis pairs. Invalid_Input
   --  for a coefficient that is not finite; No_Value on overflow.
   procedure Is_Derivation
     (M : Matrix8; Result : out Boolean; Err : out Error);

   --  True when M(xy) = M(x) M(y) for all basis pairs.
   procedure Is_Automorphism
     (M : Matrix8; Result : out Boolean; Err : out Error);

   --  The largest absolute entry of the gap in the derivation rule.
   procedure Derivation_Defect
     (M : Matrix8; Result : out Num; Err : out Error);

   --  The largest absolute entry of the gap in the automorphism rule.
   procedure Automorphism_Defect
     (M : Matrix8; Result : out Num; Err : out Error);

   --  The 14 derivations D_{e_i,e_j} of the fixed pairs (1,2) .. (4,7).
   procedure Derivation_Basis (Result : out Basis14; Err : out Error);

   --  The automorphism that sends e1, e2, e4 to the triple U. Invalid_Input
   --  when U is not a basic triple of unit imaginary octonions.
   procedure Automorphism_From_Triple
     (U : Vector_Triple; Result : out Matrix8; Err : out Error);

   --  The same with a tolerance Tol >= 0 on the defining equations.
   procedure Automorphism_From_Triple_Tol
     (U : Vector_Triple; Tol : Num; Result : out Matrix8; Err : out Error);

   --  exp of D and the defect of the result. Scaling and squaring with a
   --  Taylor series of 24 terms.
   procedure Exp_Derivation
     (D      : Matrix8;
      Result : out Matrix8;
      Defect : out Num;
      Err    : out Error);

   --  L_u, R_u and L_u R_u of the left and right multiplication by U.
   procedure Triality_Matrices
     (U : Vector8; Result : out Matrix_Triple; Err : out Error);

   --  True when (u (x y)) u = (u x) (y u).
   procedure Triality_Identity_Holds
     (U, X, Y : Vector8; Result : out Boolean; Err : out Error);

end Ricemath_Algebras.Octonion_Symmetry;
