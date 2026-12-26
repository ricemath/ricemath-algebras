function [out, cov] = evaluate_u(sig, steps, inputs, covs)
    % EVALUATE_U A postfix expression with the covariance of the result;
    % an input used twice is one variable.
    %   [out, cov] = ricemath.algebras.evaluate_u(sig, steps, inputs, covs)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     steps  whole numbers: k >= 0 pushes input k;
    %            -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv.
    %     inputs  2^n by k array, one input in each column.
    %     covs  2^n by 2^n by k array, the covariance of each input.
    %
    %   Outputs:
    %     [value, covariance]: 2^n by 1 element and 2^n by 2^n covariance.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, cov] = ricemath_algebras_exact_call('evaluate_u', sig, steps, inputs, covs);
end
