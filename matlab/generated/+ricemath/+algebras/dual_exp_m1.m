function [out, varargout] = dual_exp_m1(x)
%DUAL_EXP_M1 Dual `exp_m1`: two coefficients of the value and its seeded derivative; lengths must be 2.
%   out = ricemath.algebras.dual_exp_m1(x)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     x  2-by-N, one element per column; units: as in the C library comment.
%
%   Outputs:
%     out  2-by-N; units: as in the C library comment.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('dual_exp_m1', x);
end
