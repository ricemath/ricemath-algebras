function [out, varargout] = from_axis_angle(axis, angle)
    % FROM_AXIS_ANGLE The unit quaternion of a rotation about an axis.
    %   out = ricemath.algebras.from_axis_angle(axis, angle)
    %
    %   Inputs (real arrays, converted to double):
    %     axis  3 coefficients; any length unit.
    %     angle  angle in radians.
    %
    %   Outputs:
    %     column of 4 coefficients (w, x, y, z); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('from_axis_angle', axis, angle);
end
