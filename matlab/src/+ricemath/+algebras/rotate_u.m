function [out, cov] = rotate_u(q, cq, v, cv)
    % ROTATE_U The rotation of a vector with the covariance of the result.
    %   [out, cov] = ricemath.algebras.rotate_u(q, cq, v, cv)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z).
    %     cq  3 by 3 covariance of q; unit angle^2.
    %     v  vector of 3 coefficients; unit u.
    %     cv  3 by 3 covariance of v; unit u^2.
    %
    %   Outputs:
    %     [value, covariance]: 3 by 1 vector and 3 by 3 covariance; unit u and u^2.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, cov] = ricemath_algebras_exact_call('rotate_u', q, cq, v, cv);
end
