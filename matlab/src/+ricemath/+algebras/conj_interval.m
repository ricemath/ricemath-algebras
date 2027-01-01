function [out, varargout] = conj_interval(sig, a)
    % CONJ_INTERVAL The interval conjugate.
    %   out = ricemath.algebras.conj_interval(sig, a)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 lo and row 2 hi; unit u.
    %
    %   Outputs:
    %     2 by 2^n array of intervals; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('conj_interval', sig, a);
end
