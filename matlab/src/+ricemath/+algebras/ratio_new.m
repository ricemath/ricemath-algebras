function [out, varargout] = ratio_new(num, den)
    % RATIO_NEW The fraction num/den in lowest terms (exact).
    %   out = ricemath.algebras.ratio_new(num, den)
    %
    %   Inputs (real arrays, converted to double):
    %     num  numerator, a whole number below 2^53; unit of the value.
    %     den  denominator, a whole number below 2^53; unit 1.
    %
    %   Outputs:
    %     2 by 1 column [num; den] in lowest terms, den > 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('ratio_new', num, den);
end
