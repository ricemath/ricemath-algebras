function [out, varargout] = two_term_zero_divisor_planes(levels)
    % TWO_TERM_ZERO_DIVISOR_PLANES The planes [i, j] with i < j that hold a two-term zero divisor.
    %   out = ricemath.algebras.two_term_zero_divisor_planes(levels)
    %
    %   Inputs (real arrays, converted to double):
    %     levels  integer 1 to 6, the number of doublings; unitless.
    %
    %   Outputs:
    %     2 by K array, one plane per column, in order; indices from 0; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('two_term_zero_divisor_planes', levels);
end
