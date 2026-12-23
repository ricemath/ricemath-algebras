function [out, cov] = inverse_rotation_u(q, cq)
    % INVERSE_ROTATION_U The inverse rotation with the covariance of the result.
    %   [out, cov] = ricemath.algebras.inverse_rotation_u(q, cq)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z).
    %     cq  3 by 3 covariance of q; unit angle^2.
    %
    %   Outputs:
    %     [value, covariance]: 4 by 1 quaternion and 3 by 3 covariance; unit angle^2.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, cov] = ricemath_algebras_exact_call('inverse_rotation_u', q, cq);
end
