function [out, cov] = compose_u(a, ca, b, cb)
    % COMPOSE_U The composition of two rotations with the covariance of the result.
    %   [out, cov] = ricemath.algebras.compose_u(a, ca, b, cb)
    %
    %   Inputs (real arrays, converted to double):
    %     a  quaternion (w, x, y, z).
    %     ca  3 by 3 covariance of a; unit angle^2.
    %     b  quaternion (w, x, y, z).
    %     cb  3 by 3 covariance of b; unit angle^2.
    %
    %   Outputs:
    %     [value, covariance]: 4 by 1 quaternion and 3 by 3 covariance; unit angle^2.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, cov] = ricemath_algebras_exact_call('compose_u', a, ca, b, cb);
end
