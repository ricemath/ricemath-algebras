function [out, varargout] = octonion_nearest(order, p)
    % OCTONION_NEAREST The integral octonion of an order nearest to a float point.
    %   out = ricemath.algebras.octonion_nearest(order, p)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     p  8 finite coordinates (not doubled); unit u.
    %
    %   Outputs:
    %     column of 8 doubled coordinates; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('octonion_nearest', order, p);
end
