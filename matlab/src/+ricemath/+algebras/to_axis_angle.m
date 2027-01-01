function [axis, angle] = to_axis_angle(q)
    % TO_AXIS_ANGLE The axis and the angle of a rotation quaternion.
    %   [axis, angle] = ricemath.algebras.to_axis_angle(q)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z).
    %
    %   Outputs:
    %     [axis, angle]: column of 3 coefficients and the angle in radians.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [axis, angle] = ricemath_algebras_exact_call('to_axis_angle', q);
end
