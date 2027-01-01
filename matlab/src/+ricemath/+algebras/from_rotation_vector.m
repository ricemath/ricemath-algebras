function [out, varargout] = from_rotation_vector(vector)
    % FROM_ROTATION_VECTOR The unit quaternion of a rotation vector.
    %   out = ricemath.algebras.from_rotation_vector(vector)
    %
    %   Inputs (real arrays, converted to double):
    %     vector  3 coefficients; the length is the angle in radians.
    %
    %   Outputs:
    %     column of 4 coefficients (w, x, y, z); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('from_rotation_vector', vector);
end
