function [out, varargout] = big_ratio_quotient(x, y)
    % BIG_RATIO_QUOTIENT The exact quotient x/y of two big fractions in decimal text.
    %   out = ricemath.algebras.big_ratio_quotient(x, y)
    %
    %   Inputs (real arrays, converted to double):
    %     x  text 'p/q' or 'p'; unit u.
    %     y  text 'p/q' or 'p'; unit v.
    %
    %   Outputs:
    %     text 'p/q' in lowest terms; unit u/v. y = 0 gives a no_value error.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('big_ratio_quotient', x, y);
end
