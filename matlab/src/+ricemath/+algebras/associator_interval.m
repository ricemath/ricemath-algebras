function [out, varargout] = associator_interval(sig, a, b, c)
    % ASSOCIATOR_INTERVAL The interval associator (a b) c - a (b c).
    %   out = ricemath.algebras.associator_interval(sig, a, b, c)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 lo and row 2 hi; unit u.
    %     b  same layout as a; unit v.
    %     c  same layout as a; unit w.
    %
    %   Outputs:
    %     2 by 2^n array of intervals; unit u v w.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_exact_call('associator_interval', sig, a, b, c);
end
