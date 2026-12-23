function [out, varargout] = ratio_inverse(num, den)
    % RATIO_INVERSE The exact inverse 1/x of a fraction.
    %   out = ricemath.algebras.ratio_inverse(num, den)
    %
    %   Inputs (real arrays, converted to double):
    %     num  numerator, a whole number below 2^53; unit u.
    %     den  denominator, a whole number below 2^53; unit 1.
    %
    %   Outputs:
    %     2 by 1 column [num; den]; the unit is 1/u. A zero numerator gives a no_value error.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('ratio_inverse', num, den);
end
