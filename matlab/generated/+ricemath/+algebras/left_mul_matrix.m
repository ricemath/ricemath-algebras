function out = left_mul_matrix(sig, x1)
%LEFT_MUL_MATRIX Row-major left multiplication matrix, retaining the units of a.
%   out = ricemath.algebras.left_mul_matrix(sig, x1)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%     x1  element coefficients, real part first; units: as in the C library comment.
%
%   Outputs:
%     out  column vector of the matrix, row-major, (2^numel(sig))^2 values.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('left_mul_matrix', sig, x1);
end
