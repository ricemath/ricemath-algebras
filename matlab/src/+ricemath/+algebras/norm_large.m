function [out, varargout] = norm_large(gammas, a)
    % NORM_LARGE Norm of a large-dimension Cayley-Dickson element.
    %   out = ricemath.algebras.norm_large(gammas, a)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('norm_large', gammas, a);
end
