function [out, varargout] = derivation_matrix_i64(a, b)
    % DERIVATION_MATRIX_I64 Exact derivation matrix of the pair a, b of integer octonions.
    %   out = ricemath.algebras.derivation_matrix_i64(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  octonion, 8 whole numbers; unit of the octonion unit.
    %     b  octonion, 8 whole numbers.
    %
    %   Outputs:
    %     8 by 8 matrix of whole numbers.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('derivation_matrix_i64', a, b);
end
