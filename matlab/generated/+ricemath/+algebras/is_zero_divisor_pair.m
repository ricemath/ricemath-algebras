function [out, varargout] = is_zero_divisor_pair(sig, x1, x2)
%IS_ZERO_DIVISOR_PAIR Tests a nonzero ordered zero-divisor pair exactly; out receives `int32_t` 0 or 1 (dimensionless).
%   out = ricemath.algebras.is_zero_divisor_pair(sig, x1, x2)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%     x1  element coefficients, real part first; units: as in the C library comment.
%     x2  element coefficients, real part first; units: as in the C library comment.
%
%   Outputs:
%     out  scalar.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('is_zero_divisor_pair', sig, x1, x2);
end
