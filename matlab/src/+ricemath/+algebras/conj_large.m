function [out, varargout] = conj_large(gammas, a)
    % CONJ_LARGE Conjugate of a large-dimension Cayley-Dickson element.
    %   out = ricemath.algebras.conj_large(gammas, a)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('conj_large', gammas, a);
end
