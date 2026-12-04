function out = split_quaternion_from_matrix(m)
%SPLIT_QUATERNION_FROM_MATRIX Split quaternion (unitless) of matrix entries `m` (row-major); `m` and out hold exactly four doubles.
%   out = ricemath.algebras.split_quaternion_from_matrix(m)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     m  4-by-N, one element per column; units: unitless.
%
%   Outputs:
%     out  4-by-N; units: unitless.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('split_quaternion_from_matrix', m);
end
