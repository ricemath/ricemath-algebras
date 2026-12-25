function [out, varargout] = is_automorphism_i64(m)
    % IS_AUTOMORPHISM_I64 Exact test whether an integer matrix is an automorphism.
    %   out = ricemath.algebras.is_automorphism_i64(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix of the octonion basis; unitless, whole numbers.
    %
    %   Outputs:
    %     logical.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('is_automorphism_i64', m);
end
