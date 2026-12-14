--  Errors are values. Each variant of the Rust Error has a kind.

package Ricemath_Algebras.Errors
  with
    SPARK_Mode => Off
    --  Text references are access values, which SPARK does not support.
is

   type Text is access constant String;

   type Error_Kind is (No_Error, Invalid_Input, No_Value);

   type Error (Kind : Error_Kind := No_Error) is record
      case Kind is
         when No_Error =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   function Invalid (Name : Text; Reason : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Reason);

   function No_Value_Error (Reason : Text) return Error
   is (Kind => No_Value, No_Value_Reason => Reason);

   Overflow_Reason : aliased constant String :=
     "the result or an intermediate value does not fit the scalar type";

   function Overflow return Error
   is (No_Value_Error (Overflow_Reason'Access));
   --  The error of a value that does not fit the scalar type.

   function Display (E : Error) return String;
   --  The Rust Display text of the error. An empty string for No_Error.

end Ricemath_Algebras.Errors;
