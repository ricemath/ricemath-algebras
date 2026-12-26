function [out, varargout] = mul_large_fast(gammas, a, b)
    % MUL_LARGE_FAST Fast O(N log N) large-dimension Cayley-Dickson product.
    %   out = ricemath.algebras.mul_large_fast(gammas, a, b)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('mul_large_fast', gammas, a, b);
end
