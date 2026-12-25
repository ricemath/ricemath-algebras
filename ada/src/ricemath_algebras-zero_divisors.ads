--  Zero divisors of the Cayley-Dickson algebras of every dimension up to 64:
--  an exact test, the annihilator, the two-term planes, and the principal
--  angles between two sedenion annihilators. Port of src/zero_divisors.rs.
--  Citation: derived and tested exactly; read: none; locator: missing.

with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Integral;
with Ricemath_Algebras.Signatures;

package Ricemath_Algebras.Zero_Divisors
  with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;

   subtype Int_Array is Ricemath_Algebras.Integral.Int_Array;
   subtype Float_Array is Ricemath_Algebras.Integral.Float_Array;

   type Side is (Left, Right);
   --  Left or right multiplication by v.

   type Test_Result is (No, Yes, Unknown);
   --  The float test may be unable to decide.

   --  Entries the work array needs: 4 to the power of Levels.
   function Work_Len (Levels : Natural) return Natural
   is (4**Levels);

   --  True when v is nonzero and the matrix of the side multiplication is
   --  singular. V has Dim entries; Work has at least Dim * Dim entries.
   --  Invalid_Input: a bad length of v or work. No_Value: overflow of the
   --  64-bit integer.
   procedure Is_Zero_Divisor_In
     (Sg     : Signatures.Signature;
      S      : Side;
      V      : Int_Array;
      Work   : in out Int_Array;
      Result : out Boolean;
      Err    : out Error);

   --  Basis of the annihilator, one vector of Dim entries per slot of Out_V
   --  (unscaled integers). Count is the dimension of the annihilator; the
   --  slots beyond the length of Out_V are counted and not written.
   procedure Annihilator_In
     (Sg    : Signatures.Signature;
      S     : Side;
      V     : Int_Array;
      Work  : in out Int_Array;
      Out_V : in out Int_Array;
      Count : out Natural;
      Err   : out Error);

   --  The float test: Yes, No or Unknown. Units of v are free.
   procedure Is_Zero_Divisor_Float_In
     (Sg     : Signatures.Signature;
      S      : Side;
      V      : Float_Array;
      Work   : in out Float_Array;
      Result : out Test_Result;
      Err    : out Error);

   --  Orthonormal basis of the annihilator of a float vector.
   procedure Annihilator_Float_In
     (Sg    : Signatures.Signature;
      S     : Side;
      V     : Float_Array;
      Work  : in out Float_Array;
      Out_V : in out Float_Array;
      Count : out Natural;
      Err   : out Error);

   --  Elements and planes of (e_i + s e_j)(e_k + t e_l) = 0 for the
   --  standard algebra of Levels (0 to 6). Dimensionless.
   procedure Two_Term_Zero_Divisor_Count
     (Levels   : Integer;
      Elements : out Natural;
      Planes   : out Natural;
      Err      : out Error);

   type Plane is array (1 .. 2) of Natural range 0 .. 63;
   type Plane_List is array (Natural range <>) of Plane;

   --  The planes (i, j) with i < j, in order; Count is the total, and the
   --  available prefix of Out_P is written.
   procedure Two_Term_Zero_Divisor_Planes
     (Levels : Integer;
      Out_P  : in out Plane_List;
      Count  : out Natural;
      Err    : out Error);

   --  Four angles (radians, ascending) between the annihilators of two
   --  sedenion zero divisors V and U (16 entries each). Out has 4 entries.
   --  Invalid_Input: bad lengths or an input that is not a zero divisor.
   --  No_Value: the test cannot decide, or the iteration does not converge.
   procedure Annihilator_Angles
     (V, U  : Float_Array;
      Out_A : in out Float_Array;
      Err   : out Error);

   --  The sedenion (0, a, 0, b) from two orthonormal octonion imaginary
   --  parts A and B (7 entries each). Out_V has 16 entries.
   procedure Zero_Divisor_From_Octonions
     (A, B  : Float_Array;
      Out_V : in out Float_Array;
      Err   : out Error);

end Ricemath_Algebras.Zero_Divisors;
