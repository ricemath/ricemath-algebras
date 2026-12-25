function [out, varargout] = derivation_matrix(a, b)
    % DERIVATION_MATRIX The derivation matrix of the pair a, b of octonions.
    %   out = ricemath.algebras.derivation_matrix(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  octonion, 8 reals; unit of the octonion unit.
    %     b  octonion, 8 reals; unit of the octonion unit.
    %
    %   Outputs:
    %     8 by 8 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('derivation_matrix', a, b);
end
