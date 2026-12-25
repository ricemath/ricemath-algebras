function [out, varargout] = triality_identity_holds(u, x, y)
    % TRIALITY_IDENTITY_HOLDS Test the triality identity for u, x, y.
    %   out = ricemath.algebras.triality_identity_holds(u, x, y)
    %
    %   Inputs (real arrays, converted to double):
    %     u  octonion, 8 reals; unit of the octonion unit.
    %     x  octonion, 8 reals.
    %     y  octonion, 8 reals.
    %
    %   Outputs:
    %     logical.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('triality_identity_holds', u, x, y);
end
