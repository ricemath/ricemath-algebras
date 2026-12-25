function [out, varargout] = octonion_norm(order, a)
    % OCTONION_NORM The norm of an integral octonion.
    %   out = ricemath.algebras.octonion_norm(order, a)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     a  8 doubled coordinates; unit u.
    %
    %   Outputs:
    %     scalar, the whole-number norm; unit u^2.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('octonion_norm', order, a);
end
