function [out, varargout] = to_rotation_vector(q)
    % TO_ROTATION_VECTOR The rotation vector of a quaternion.
    %   out = ricemath.algebras.to_rotation_vector(q)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z).
    %
    %   Outputs:
    %     column of 3 coefficients; the length is the angle in radians.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('to_rotation_vector', q);
end
