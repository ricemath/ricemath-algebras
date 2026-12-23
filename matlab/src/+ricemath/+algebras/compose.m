function [out, varargout] = compose(a, b, std_dev)
    % COMPOSE Compose two rotations a b, optionally with a standard uncertainty.
    %   out = ricemath.algebras.compose(a, b)
    %   res = ricemath.algebras.compose(a, b, std_dev)
    %
    %   Inputs (real arrays, converted to double):
    %     a  quaternion (w, x, y, z); unitless.
    %     b  quaternion (w, x, y, z); unitless.
    %     std_dev  optional cell {ca, cb} of the 3 by 3 covariances of a and b (unit angle^2).
    %
    %   Outputs:
    %     out  column of 4 coefficients. With std_dev, res is a struct with the fields value and
    %     covariance (3 by 3; unit angle^2).
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err (not with
    %   std_dev, which throws).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 3
        [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('quaternion_mul', a, b);
        return
    end
    if ~iscell(std_dev) || numel(std_dev) ~= 2
        error('ricemath:algebras:invalid_input', 'std_dev must be a cell of 2 covariances');
    end
    [value, cov] = ricemath_algebras_exact_call('compose_u', a, std_dev{1}, b, std_dev{2});
    out = struct('value', value, 'covariance', cov);
end
