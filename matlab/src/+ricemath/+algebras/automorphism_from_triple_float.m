function [out, varargout] = automorphism_from_triple_float(u, tol)
    % AUTOMORPHISM_FROM_TRIPLE_FLOAT Automorphism from a triple of units that are orthonormal to the
    %       tolerance.
    %   out = ricemath.algebras.automorphism_from_triple_float(u, tol)
    %
    %   Inputs (real arrays, converted to double):
    %     u  three octonions, 24 reals.
    %     tol  tolerance, a real; unitless.
    %
    %   Outputs:
    %     8 by 8 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('automorphism_from_triple_float', u, tol);
end
