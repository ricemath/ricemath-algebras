function [out, varargout] = mul_large_direct(gammas, a, b)
    % MUL_LARGE_DIRECT Direct O(N^2) large-dimension Cayley-Dickson product.
    %   out = ricemath.algebras.mul_large_direct(gammas, a, b)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    name = 'mul_large_direct';
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call(name, gammas, a, b);
end
