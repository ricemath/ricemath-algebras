function [out, varargout] = exact_conj(sig, a)
    % EXACT_CONJ The exact conjugate of an element with fraction coefficients.
    %   out = ricemath.algebras.exact_conj(sig, a)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array of fractions (numerators, denominators); unit u.
    %
    %   Outputs:
    %     2 by 2^n array of fractions; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('exact_conj', sig, a);
end
