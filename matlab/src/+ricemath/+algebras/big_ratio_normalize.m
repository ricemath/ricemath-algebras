function [out, varargout] = big_ratio_normalize(x)
    % BIG_RATIO_NORMALIZE A big fraction in decimal text, in lowest terms.
    %   out = ricemath.algebras.big_ratio_normalize(x)
    %
    %   Inputs (real arrays, converted to double):
    %     x  text 'p/q' or 'p' with any number of digits; unitless.
    %
    %   Outputs:
    %     text 'p/q' in lowest terms.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('big_ratio_normalize', x);
end
