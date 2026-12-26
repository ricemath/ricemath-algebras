function [out, varargout] = large_fast_multiplication_count(gammas)
    % LARGE_FAST_MULTIPLICATION_COUNT Scalar multiplication count of mul_large_fast.
    %   out = ricemath.algebras.large_fast_multiplication_count(gammas)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    name = 'large_fast_multiplication_count';
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call(name, gammas);
end
