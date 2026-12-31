function [angles, gimbal] = to_euler(q, order)
    % TO_EULER The three Euler angles of a quaternion.
    %   [angles, gimbal] = ricemath.algebras.to_euler(q, order)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z).
    %     order  0 to 11, as in from_euler.
    %
    %   Outputs:
    %     [angles, gimbal]: column of 3 angles in radians, and 1 at gimbal lock, else 0.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [angles, gimbal] = ricemath_algebras_exact_call('to_euler', q, order);
end
