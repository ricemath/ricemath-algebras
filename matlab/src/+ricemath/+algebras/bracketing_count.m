function [out, varargout] = bracketing_count(n)
    % BRACKETING_COUNT The number of bracketings of n factors (a Catalan number).
    %   out = ricemath.algebras.bracketing_count(n)
    %
    %   Inputs (real arrays, converted to double):
    %     n  number of factors, at least 1.
    %
    %   Outputs:
    %     scalar count; no value when it does not fit uint64.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('bracketing_count', n);
end
