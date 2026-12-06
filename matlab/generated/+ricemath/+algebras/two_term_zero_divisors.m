function [out, varargout] = two_term_zero_divisors(sig)
%TWO_TERM_ZERO_DIVISORS Two-term zero-divisor pairs `[i,j,s,k,l,t]` (dimensionless); writes the available prefix, preserves unused slots, and returns the total in `out_count`.
%   out = ricemath.algebras.two_term_zero_divisors(sig)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%
%   Outputs:
%     out  column vector of the entries [i,j,s,k,l,t], one entry after the other.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('two_term_zero_divisors', sig);
end
