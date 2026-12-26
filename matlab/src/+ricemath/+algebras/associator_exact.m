function [out, varargout] = associator_exact(sig, a, b, c)
    % ASSOCIATOR_EXACT The exact associator (a b) c - a (b c) of three elements.
    %   out = ricemath.algebras.associator_exact(sig, a, b, c)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 numerators and row 2 denominators; unit u.
    %     b  2 by 2^n array, row 1 numerators and row 2 denominators; unit v.
    %     c  2 by 2^n array, row 1 numerators and row 2 denominators; unit w.
    %
    %   Outputs:
    %     2 by 2^n array of fractions; unit u v w.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    fn = 'associator_exact';
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call(fn, sig, a, b, c);
end
