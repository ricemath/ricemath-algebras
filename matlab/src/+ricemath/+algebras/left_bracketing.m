function [out, varargout] = left_bracketing(n)
    % LEFT_BRACKETING The step codes of the left bracketing ((x0 x1) x2) ... of n factors.
    %   out = ricemath.algebras.left_bracketing(n)
    %
    %   Inputs (real arrays, converted to double):
    %     n  number of factors, at least 1.
    %
    %   Outputs:
    %     column of 2n - 1 step codes.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('left_bracketing', n);
end
