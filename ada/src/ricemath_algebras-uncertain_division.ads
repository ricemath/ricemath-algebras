--  Quotients and postfix expressions with a covariance, as in
--  src/uncertainty.rs: div_right_u, div_left_u and evaluate_u.
--  Citation: definitions; read: none; locator: missing.

with Ricemath_Algebras.Errors;
with Ricemath_Algebras.Signatures;

generic
   type Real is digits <>;
package Ricemath_Algebras.Uncertain_Division
  with
    SPARK_Mode => Off
    --  The unit does float arithmetic and uses error text access values.
is
   use Ricemath_Algebras.Errors;
   use Ricemath_Algebras.Signatures;

   type Element is array (Natural range <>) of Real;
   --  Coordinates in basis order, or a covariance matrix of Dim * Dim
   --  numbers row by row.

   type Step_Array is array (Natural range <>) of Integer;
   --  Step codes of a postfix expression, as in the C library: K >= 0
   --  pushes input K, then the codes below.

   Step_Mul  : constant := -1;
   Step_Add  : constant := -2;
   Step_Sub  : constant := -3;
   Step_Neg  : constant := -4;
   Step_Conj : constant := -5;
   Step_Inv  : constant := -6;

   --  a inverse(b) and its covariance Cov (Dim * Dim values). Cov_A and
   --  Cov_B must be finite, symmetric and positive. Invalid_Input: a, b,
   --  the covariances, o, cov; No_Value as Division.Div_Right.
   procedure Div_Right_U
     (Sig            : Signature;
      A, Cov_A       : Element;
      B, Cov_B       : Element;
      O, Cov         : in out Element;
      E              : out Error);

   --  inverse(b) a and its covariance; errors as Div_Right_U.
   procedure Div_Left_U
     (Sig            : Signature;
      A, Cov_A       : Element;
      B, Cov_B       : Element;
      O, Cov         : in out Element;
      E              : out Error);

   --  Value O (Dim values) and covariance Cov (Dim * Dim values) of the
   --  postfix expression Steps. Inputs holds Input_Count * Dim numbers and
   --  Covs holds Input_Count * Dim * Dim. An input that occurs twice is one
   --  variable. Invalid_Input for a bad expression, element or covariance;
   --  No_Value for a zero inverse or an overflow.
   procedure Evaluate_U
     (Sig         : Signature;
      Steps       : Step_Array;
      Inputs      : Element;
      Covs        : Element;
      Input_Count : Natural;
      O, Cov      : in out Element;
      E           : out Error);
end Ricemath_Algebras.Uncertain_Division;
