function [out, varargout] = interval_norm(sig, a)
    % INTERVAL_NORM An interval that holds the norm of an element with interval coefficients.
    %   out = ricemath.algebras.interval_norm(sig, a)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 lo and row 2 hi; unit u.
    %
    %   Outputs:
    %     2 by 1 column [lo; hi]; unit u^2.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('interval_norm', sig, a);
end
