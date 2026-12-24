function [out, varargout] = exact_mul(sig, a, b)
    % EXACT_MUL The exact product a b of two elements with fraction coefficients.
    %   out = ricemath.algebras.exact_mul(sig, a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 numerators and row 2 denominators; unit u.
    %     b  same layout as a; unit v.
    %
    %   Outputs:
    %     2 by 2^n array of fractions; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('exact_mul', sig, a, b);
end
