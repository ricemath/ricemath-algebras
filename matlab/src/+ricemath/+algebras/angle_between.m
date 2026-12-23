function [out, varargout] = angle_between(a, b)
    % ANGLE_BETWEEN The angle between two rotations.
    %   out = ricemath.algebras.angle_between(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  quaternion (w, x, y, z).
    %     b  quaternion (w, x, y, z).
    %
    %   Outputs:
    %     angle in radians.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('angle_between', a, b);
end
