function [out, varargout] = derivation_matrix_i64(a, b)
    % DERIVATION_MATRIX_I64 The derivation matrix D(a, b) of the octonions, exact.
    %   out = ricemath.algebras.derivation_matrix_i64(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  8 by 1 octonion of whole numbers (e0 to e7); unit u.
    %     b  8 by 1 octonion of whole numbers (e0 to e7); unit u.
    %
    %   Outputs:
    %     8 by 8 matrix; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('derivation_matrix_i64', a, b);
end
