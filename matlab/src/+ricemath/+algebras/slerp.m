function [out, varargout] = slerp(a, b, t)
    % SLERP Spherical interpolation between two rotations.
    %   out = ricemath.algebras.slerp(a, b, t)
    %
    %   Inputs (real arrays, converted to double):
    %     a  quaternion (w, x, y, z).
    %     b  quaternion (w, x, y, z).
    %     t  fraction of the way, unitless.
    %
    %   Outputs:
    %     column of 4 coefficients.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('slerp', a, b, t);
end
