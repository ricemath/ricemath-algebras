function [out, cov] = div_right_u(sig, a, ca, b, cb)
    % DIV_RIGHT_U The right quotient a inverse(b) with the covariance of the result.
    %   [out, cov] = ricemath.algebras.div_right_u(sig, a, ca, b, cb)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     a  2^n coefficients; unit u.
    %     ca  2^n by 2^n covariance of a; unit u^2.
    %     b  2^n coefficients; unit v.
    %     cb  2^n by 2^n covariance of b; unit v^2.
    %
    %   Outputs:
    %     [value, covariance]: 2^n by 1 element and 2^n by 2^n covariance; unit u/v and (u/v)^2.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, cov] = ricemath_algebras_exact_call('div_right_u', sig, a, ca, b, cb);
end
