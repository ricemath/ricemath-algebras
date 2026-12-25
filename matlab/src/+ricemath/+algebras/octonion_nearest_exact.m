function [out, varargout] = octonion_nearest_exact(order, p)
    % OCTONION_NEAREST_EXACT The integral octonion of an order nearest to an exact point.
    %   out = ricemath.algebras.octonion_nearest_exact(order, p)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     p  2-by-8 array of fractions (numerators in row 1, positive denominators in row 2; not
    %       doubled); unit u.
    %
    %   Outputs:
    %     column of 8 doubled coordinates; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('octonion_nearest_exact', order, p);
end
