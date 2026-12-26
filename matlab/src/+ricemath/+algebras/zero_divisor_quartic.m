function [out, varargout] = zero_divisor_quartic(v)
    % ZERO_DIVISOR_QUARTIC The exact quartic of a sedenion; it is 0 only for zero and zero divisors.
    %   out = ricemath.algebras.zero_divisor_quartic(v)
    %
    %   Inputs (real arrays, converted to double):
    %     v  2 by 16 array of fractions (numerators in row 1, denominators in row 2); unit u.
    %
    %   Outputs:
    %     2 by 1 fraction; unit u^4.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('zero_divisor_quartic', v);
end
