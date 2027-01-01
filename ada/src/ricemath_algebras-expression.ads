with Interfaces;
with Ricemath_Algebras.Errors;

package Ricemath_Algebras.Expression
  with
    SPARK_Mode => Off
    --  The unit uses error text access values.
is
   use Ricemath_Algebras.Errors;

   type Step_Kind is (Input, Mul, Add, Sub, Neg, Conj, Inv);
   --  Input pushes input number Step.Input_No. Mul, Add and Sub pop two
   --  elements. Neg, Conj and Inv replace the top element.

   type Step is record
      Kind     : Step_Kind := Input;
      Input_No : Natural := 0;
   end record;
   --  One step of an expression in postfix order. Input_No is used only
   --  when Kind is Input.

   type Step_Array is array (Natural range <>) of Step;

   procedure Check_Expression
     (Steps       : Step_Array;
      Input_Count : Natural;
      Stack_Size  : out Natural;
      Err         : out Error);
   --  Stack_Size is the number of elements that evaluation needs.
   --  Invalid_Input
   --  names steps for a bad step, an input number at or above Input_Count,
   --  or a final stack that does not hold exactly one element.

   procedure Left_Bracketing
     (N     : Natural;
      Item  : out Step_Array;
      Count : out Natural;
      Err   : out Error);
   --  ((x0 x1) x2) ... of N factors: 2N-1 steps. Invalid_Input names n for
   --  N below 1, or out for an output that is too short.

   procedure Right_Bracketing
     (N     : Natural;
      Item  : out Step_Array;
      Count : out Natural;
      Err   : out Error);
   --  x0 (x1 (x2 ...)) of N factors: 2N-1 steps. Errors as Left_Bracketing.

   procedure Balanced_Bracketing
     (N     : Natural;
      Item  : out Step_Array;
      Count : out Natural;
      Err   : out Error);
   --  The bracketing that splits the factors in halves at every level (the
   --  left half gets N/2). Errors as Left_Bracketing.

   procedure Bracketing_Length
     (N : Natural; Count : out Natural; Err : out Error);
   --  Number of steps (2N-1) of a bracketing of N factors. Invalid_Input
   --  names n for N below 1.

   procedure Bracketing_Count
     (N : Natural; Count : out Interfaces.Unsigned_64; Ok : out Boolean);
   --  The Catalan number C(N-1). Ok is False for N = 0 or when the count
   --  does not fit in 64 bits.

   procedure Next_Bracketing
     (Word : in out Step_Array; Changed : out Boolean; Err : out Error);
   --  Replaces Word (a bracketing) by the next one in the documented order
   --  and renumbers the inputs. Changed is False and Word is unchanged when
   --  Word is the last one (the left bracketing). Invalid_Input names word
   --  for a step other than Input or Mul, or for a bad shape.
end Ricemath_Algebras.Expression;
