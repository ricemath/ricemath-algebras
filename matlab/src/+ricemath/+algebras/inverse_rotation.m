function out = inverse_rotation(q, std_dev)
    % INVERSE_ROTATION The inverse of a rotation, optionally with a standard uncertainty.
    %   out = ricemath.algebras.inverse_rotation(q)
    %   res = ricemath.algebras.inverse_rotation(q, std_dev)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z); unitless.
    %     std_dev  optional 3 by 3 covariance of q; unit angle^2.
    %
    %   Outputs:
    %     out  column of 4 coefficients. With std_dev, res is a struct with the fields value and
    %     covariance (3 by 3; unit angle^2).
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 2
        out = ricemath_algebras_exact_call('inverse_rotation_u', q, zeros(3));
        return
    end
    [value, cov] = ricemath_algebras_exact_call('inverse_rotation_u', q, std_dev);
    out = struct('value', value, 'covariance', cov);
end
