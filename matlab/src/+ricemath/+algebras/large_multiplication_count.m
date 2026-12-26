function [out, varargout] = large_multiplication_count(gammas)
    % LARGE_MULTIPLICATION_COUNT Scalar multiplication count of mul_large.
    %   out = ricemath.algebras.large_multiplication_count(gammas)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call( ...
        'large_multiplication_count', gammas);
end
