function [out, varargout] = integral_octonion_mul(order, a, b)
    % INTEGRAL_OCTONION_MUL The product of two integral octonions of one order.
    %   out = ricemath.algebras.integral_octonion_mul(order, a, b)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     a  8 doubled coordinates; unit u.
    %     b  8 doubled coordinates; unit v.
    %
    %   Outputs:
    %     column of 8 doubled coordinates; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('integral_octonion_mul', order, a, b);
end
