function [out, varargout] = split_quaternion_from_matrix(m)
%SPLIT_QUATERNION_FROM_MATRIX Split quaternion (unitless) of matrix entries `m` (row-major); `m` and out hold exactly four doubles.
%   out = ricemath.algebras.split_quaternion_from_matrix(m)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     m  4-by-N, one element per column; units: unitless.
%
%   Outputs:
%     out  4-by-N; units: unitless.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('split_quaternion_from_matrix', m);
end
