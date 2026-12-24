function [out, varargout] = rotate(q, v, std_dev)
    % ROTATE Rotate a vector by a unit quaternion, optionally with a standard uncertainty.
    %   out = ricemath.algebras.rotate(q, v)
    %   res = ricemath.algebras.rotate(q, v, std_dev)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z); unitless.
    %     v  vector of 3 coefficients; unit u.
    %     std_dev  optional cell {cq, cv} of the 3 by 3 covariances of q (unit angle^2) and of v
    %       (unit u^2).
    %
    %   Outputs:
    %     out  column of 3 coefficients; unit u. With std_dev, res is a struct with the fields
    %     value (the column) and covariance (3 by 3; unit u^2).
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err (not with
    %   std_dev, which throws).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 3
        [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('rotate', q, v);
        return
    end
    if ~iscell(std_dev) || numel(std_dev) ~= 2
        error('ricemath:algebras:invalid_input', 'std_dev must be a cell of 2 covariances');
    end
    [value, cov] = ricemath_algebras_exact_call('rotate_u', q, std_dev{1}, v, std_dev{2});
    out = struct('value', value, 'covariance', cov);
end
