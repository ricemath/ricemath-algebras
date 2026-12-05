function out = dual_atan(x)
%DUAL_ATAN Dual `atan`: two coefficients of the value and its seeded derivative; lengths must be 2.
%   out = ricemath.algebras.dual_atan(x)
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
  out = ricemath_algebras_call('dual_atan', x);
end
