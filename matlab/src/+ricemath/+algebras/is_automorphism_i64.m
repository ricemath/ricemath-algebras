function [out, varargout] = is_automorphism_i64(m)
    % IS_AUTOMORPHISM_I64 Test that a matrix is an automorphism of the octonions, exact.
    %   out = ricemath.algebras.is_automorphism_i64(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix of whole numbers; unit u.
    %
    %   Outputs:
    %     scalar 1 or 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('is_automorphism_i64', m);
end
