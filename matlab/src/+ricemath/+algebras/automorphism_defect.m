function [out, varargout] = automorphism_defect(m)
    % AUTOMORPHISM_DEFECT Largest violation of the automorphism rule by a matrix.
    %   out = ricemath.algebras.automorphism_defect(m)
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
        ricemath_algebras_octonion_call('automorphism_defect', m);
end
