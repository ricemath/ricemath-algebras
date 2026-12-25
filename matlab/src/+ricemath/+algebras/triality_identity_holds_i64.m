function [out, varargout] = triality_identity_holds_i64(u, x, y)
    % TRIALITY_IDENTITY_HOLDS_I64 Exact test of the triality identity for integer octonions.
    %   out = ricemath.algebras.triality_identity_holds_i64(u, x, y)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 whole numbers.
    %     x  8 whole numbers.
    %     y  8 whole numbers.
    %
    %   Outputs:
    %     logical.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('triality_identity_holds_i64', u, x, y);
end
