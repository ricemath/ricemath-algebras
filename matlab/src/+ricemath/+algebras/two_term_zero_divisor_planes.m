function [out, varargout] = two_term_zero_divisor_planes(levels)
    % TWO_TERM_ZERO_DIVISOR_PLANES The planes [i, j] (i < j) of the two-term zero divisors.
    %   out = ricemath.algebras.two_term_zero_divisor_planes(levels)
    %
    %   Inputs (real arrays, converted to double):
    %     levels  number of doublings, 4 to 6; unitless.
    %
    %   Outputs:
    %     count by 2 array, one plane per row; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('two_term_zero_divisor_planes', levels);
end
