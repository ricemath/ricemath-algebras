function [out, varargout] = is_derivation(m)
    % IS_DERIVATION Test that a matrix is a derivation of the octonions, floats.
    %   out = ricemath.algebras.is_derivation(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix; unit u.
    %
    %   Outputs:
    %     scalar 1 or 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('is_derivation', m);
end
