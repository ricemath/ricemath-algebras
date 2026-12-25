function [out, varargout] = octonion_for_each(order, n)
    % OCTONION_FOR_EACH All integral octonions of an order with norm n, in the library order.
    %   out = ricemath.algebras.octonion_for_each(order, n)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     n  positive whole number; unit u^2.
    %
    %   Outputs:
    %     8-by-K array, one doubled octonion per column, K = octonion_count(n) (at most 2^20); unit
    %       u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('octonion_for_each', order, n);
end
