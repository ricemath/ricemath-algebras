function [out, varargout] = bracketing_length(n)
    % BRACKETING_LENGTH The number of steps of a bracketing of n factors.
    %   out = ricemath.algebras.bracketing_length(n)
    %
    %   Inputs (real arrays, converted to double):
    %     n  number of factors, at least 1; unitless.
    %
    %   Outputs:
    %     scalar 2n - 1; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('bracketing_length', n);
end
