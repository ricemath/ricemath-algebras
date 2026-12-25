function [out, varargout] = is_automorphism(m)
    % IS_AUTOMORPHISM Test whether a matrix is an automorphism of the octonions.
    %   out = ricemath.algebras.is_automorphism(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix of the octonion basis; unitless.
    %
    %   Outputs:
    %     logical.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('is_automorphism', m);
end
