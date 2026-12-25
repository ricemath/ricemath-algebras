function [out, varargout] = is_zero_divisor_in(sig, side, v)
    % IS_ZERO_DIVISOR_IN Exact test whether an element is a zero divisor of the algebra of the
    %       signature (dimension to 64).
    %   out = ricemath.algebras.is_zero_divisor_in(sig, side, v)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     side  'left' (v w = 0) or 'right' (w v = 0), or the code 0 or 1; unitless.
    %     v  element, 2^n whole numbers (n is the length of sig); unit of the algebra.
    %
    %   Outputs:
    %     logical; true for a zero divisor.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('is_zero_divisor_in', sig, side, v);
end
