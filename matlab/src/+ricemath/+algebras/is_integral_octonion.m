function [out, varargout] = is_integral_octonion(order, x)
    % IS_INTEGRAL_OCTONION Test whether eight doubled coordinates are an integral octonion of an
    %   order.
    %   out = ricemath.algebras.is_integral_octonion(order, x)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     x  8 doubled coordinates; unit u.
    %
    %   Outputs:
    %     0 or 1 (scalar); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('is_integral_octonion', order, x);
end
