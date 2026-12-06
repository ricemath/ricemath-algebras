function [out, varargout] = right_mul_matrix(sig, x1)
%RIGHT_MUL_MATRIX Row-major right multiplication matrix, retaining the units of a.
%   out = ricemath.algebras.right_mul_matrix(sig, x1)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%     x1  element coefficients, real part first; units: as in the C library comment.
%
%   Outputs:
%     out  column vector of the matrix, row-major, (2^numel(sig))^2 values.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('right_mul_matrix', sig, x1);
end
