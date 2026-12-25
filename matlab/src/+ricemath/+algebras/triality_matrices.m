function [out, varargout] = triality_matrices(u)
    % TRIALITY_MATRICES The three triality matrices of an octonion, floats.
    %   out = ricemath.algebras.triality_matrices(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 by 1 octonion (e0 to e7); unit u.
    %
    %   Outputs:
    %     8 by 8 by 3 array; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('triality_matrices', u);
end
