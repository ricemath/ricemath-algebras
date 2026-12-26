function [out, varargout] = mul_large(gammas, a, b)
    % MUL_LARGE Large-dimension Cayley-Dickson product (N = 2..4096).
    %   out = ricemath.algebras.mul_large(gammas, a, b)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('mul_large', gammas, a, b);
end
