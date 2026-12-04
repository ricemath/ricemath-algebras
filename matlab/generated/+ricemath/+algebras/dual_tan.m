function out = dual_tan(x)
%DUAL_TAN Dual `tan`: two coefficients of the value and its seeded derivative; lengths must be 2.
%   out = ricemath.algebras.dual_tan(x)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     x  2-by-N, one element per column; units: as in the C library comment.
%
%   Outputs:
%     out  2-by-N; units: as in the C library comment.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('dual_tan', x);
end
