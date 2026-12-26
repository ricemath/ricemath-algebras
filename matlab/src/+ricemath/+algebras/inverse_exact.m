function [out, varargout] = inverse_exact(sig, a)
    % INVERSE_EXACT The exact inverse of an element with fraction coefficients.
    %   out = ricemath.algebras.inverse_exact(sig, a)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 numerators and row 2 denominators; unit u.
    %
    %   Outputs:
    %     2 by 2^n array of fractions; unit 1/u. A zero norm is a no value error.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('inverse_exact', sig, a);
end
