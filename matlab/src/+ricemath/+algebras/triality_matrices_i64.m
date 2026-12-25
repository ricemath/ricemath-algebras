function [out, varargout] = triality_matrices_i64(u)
    % TRIALITY_MATRICES_I64 Exact triality matrices of an integer unit octonion.
    %   out = ricemath.algebras.triality_matrices_i64(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  octonion, 8 whole numbers.
    %
    %   Outputs:
    %     8 by 8 by 3 array of whole numbers.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('triality_matrices_i64', u);
end
