function out = mul_std_dev(sig, a, b, std_dev)
    % MUL_STD_DEV The product a b, optionally with a standard uncertainty.
    %   out = ricemath.algebras.mul_std_dev(sig, a, b)
    %   res = ricemath.algebras.mul_std_dev(sig, a, b, std_dev)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2^n coefficients; unit u.
    %     b  2^n coefficients; unit v.
    %     std_dev  optional cell {ca, cb} of the 2^n by 2^n covariances of a (unit u^2) and b
    %       (unit v^2).
    %
    %   Outputs:
    %     out  column of 2^n coefficients; unit u v. With std_dev, res is a struct with the fields
    %     value and covariance (2^n by 2^n; unit (u v)^2).
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 4
        out = ricemath.algebras.cd_mul(sig, a, b);
        return
    end
    if ~iscell(std_dev) || numel(std_dev) ~= 2
        error('ricemath:algebras:invalid_input', 'std_dev must be a cell of 2 covariances');
    end
    [value, cov] = ricemath_algebras_exact_call('mul_u', sig, a, std_dev{1}, b, std_dev{2});
    out = struct('value', value, 'covariance', cov);
end
