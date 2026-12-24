function [out, varargout] = interval_inverse(sig, a)
    % INTERVAL_INVERSE An interval inverse of an element with interval coefficients.
    %   out = ricemath.algebras.interval_inverse(sig, a)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 lo and row 2 hi; unit u.
    %
    %   Outputs:
    %     2 by 2^n array of intervals; unit 1/u.
    %     A norm interval that holds 0 gives a no_value error.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('interval_inverse', sig, a);
end
