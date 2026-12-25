function [out, varargout] = derivation_defect(m)
    % DERIVATION_DEFECT Largest violation of the derivation rule by a matrix.
    %   out = ricemath.algebras.derivation_defect(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix of the octonion basis; unitless.
    %
    %   Outputs:
    %     scalar; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('derivation_defect', m);
end
