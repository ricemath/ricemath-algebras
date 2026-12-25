function [out, varargout] = automorphism_from_triple_float(u, tol)
    % AUTOMORPHISM_FROM_TRIPLE_FLOAT The automorphism of a triple of octonions that are
    %   orthonormal within a tolerance.
    %   out = ricemath.algebras.automorphism_from_triple_float(u, tol)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 by 3 array: three octonions, one per column; unit u.
    %     tol  non-negative number, the tolerance of the checks; unit u.
    %
    %   Outputs:
    %     8 by 8 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('automorphism_from_triple_float', u, tol);
end
