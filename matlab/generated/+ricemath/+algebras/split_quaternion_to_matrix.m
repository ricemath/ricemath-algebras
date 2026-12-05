function [out, varargout] = split_quaternion_to_matrix(q)
%SPLIT_QUATERNION_TO_MATRIX Matrix entries (row-major, unitless) of split quaternion `q`; `q` and out hold exactly four doubles.
%   out = ricemath.algebras.split_quaternion_to_matrix(q)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     q  4-by-N, one element per column; units: as in the C library comment.
%
%   Outputs:
%     out  4-by-N; units: as in the C library comment.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('split_quaternion_to_matrix', q);
end
