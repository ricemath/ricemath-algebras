function [out, varargout] = interval_mul(sig, a, b)
    % INTERVAL_MUL An interval product that holds the product of every pair of elements.
    %   out = ricemath.algebras.interval_mul(sig, a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2 by 2^n array, row 1 lo and row 2 hi; unit u.
    %     b  same layout as a; unit v.
    %
    %   Outputs:
    %     2 by 2^n array of intervals; unit u v.
    %     The bound holds for every bracketing of a chain of products.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('interval_mul', sig, a, b);
end
