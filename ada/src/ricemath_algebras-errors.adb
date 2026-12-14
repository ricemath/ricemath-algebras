package body Ricemath_Algebras.Errors
  with
    SPARK_Mode => Off
    --  The body has the same mode as its spec.
is

   function Display (E : Error) return String is
   begin
      case E.Kind is
         when No_Error      =>
            return "";

         when Invalid_Input =>
            return "invalid input " & E.Name.all & ": " & E.Reason.all;

         when No_Value      =>
            return "no value: " & E.No_Value_Reason.all;
      end case;
   end Display;

end Ricemath_Algebras.Errors;
