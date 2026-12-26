function [out, varargout] = div_right_exact(sig, a, b)
    % DIV_RIGHT_EXACT The exact right quotient a inverse(b).
    %   out = ricemath.algebras.div_right_exact(sig, a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 numerators and row 2 denominators; unit u.
    %     b  2 by 2^n array, row 1 numerators and row 2 denominators; unit v.
    %
    %   Outputs:
    %     2 by 2^n array of fractions; unit u/v. A zero norm of b is a no value error.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('div_right_exact', sig, a, b);
end
