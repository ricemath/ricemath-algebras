function [out, varargout] = is_zero_divisor_in(sig, side, v)
    % IS_ZERO_DIVISOR_IN Exact test: does v have a nonzero w with v w = 0 (left) or w v = 0 (right).
    %   out = ricemath.algebras.is_zero_divisor_in(sig, side, v)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  gamma list, each -1, 0 or 1, at most 6 entries (dimension 2^length); unitless.
    %     side  0 (left: v w = 0) or 1 (right: w v = 0); unitless.
    %     v  2^length(sig) whole numbers; unit u.
    %
    %   Outputs:
    %     scalar 1 (zero divisor) or 0; the zero element gives 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('is_zero_divisor_in', sig, side, v);
end
