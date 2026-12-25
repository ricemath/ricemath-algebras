function [out, varargout] = derivation_matrix(a, b)
    % DERIVATION_MATRIX The derivation matrix D(a, b) of the octonions, floats.
    %   out = ricemath.algebras.derivation_matrix(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  8 by 1 octonion (e0 to e7); unit u.
    %     b  8 by 1 octonion (e0 to e7); unit u.
    %
    %   Outputs:
    %     8 by 8 matrix; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('derivation_matrix', a, b);
end
