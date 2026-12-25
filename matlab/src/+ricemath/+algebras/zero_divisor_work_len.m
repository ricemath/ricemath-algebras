function [out, varargout] = zero_divisor_work_len(levels)
    % ZERO_DIVISOR_WORK_LEN Work length 4^levels for the zero divisor functions.
    %   out = ricemath.algebras.zero_divisor_work_len(levels)
    %
    %   Inputs (real arrays, converted to double):
    %     levels  number of doublings, a whole number to 6; unitless.
    %
    %   Outputs:
    %     scalar count; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('zero_divisor_work_len', levels);
end
