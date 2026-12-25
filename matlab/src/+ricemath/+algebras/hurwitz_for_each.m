function [out, varargout] = hurwitz_for_each(n)
    % HURWITZ_FOR_EACH All Hurwitz quaternions of norm n, in the library order.
    %   out = ricemath.algebras.hurwitz_for_each(n)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     n  positive whole number; unit u^2.
    %
    %   Outputs:
    %     4-by-K array, one doubled quaternion per column, K = hurwitz_count(n) (at most 2^20); unit
    %       u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_for_each', n);
end
