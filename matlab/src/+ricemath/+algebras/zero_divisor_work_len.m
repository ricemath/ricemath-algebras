function [out, varargout] = zero_divisor_work_len(levels)
    % ZERO_DIVISOR_WORK_LEN Work length that the zero divisor functions need for a number of
    %   doublings.
    %   out = ricemath.algebras.zero_divisor_work_len(levels)
    %
    %   Inputs (real arrays, converted to double):
    %     levels  integer 0 to 6, the number of doublings; unitless.
    %
    %   Outputs:
    %     scalar 4^levels, the entries of a work array; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('zero_divisor_work_len', levels);
end
