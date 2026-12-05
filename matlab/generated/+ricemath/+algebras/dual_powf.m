function out = dual_powf(x, p)
%DUAL_POWF Dual `powf`: two coefficients of the value and its seeded derivative; lengths must be 2.
%   out = ricemath.algebras.dual_powf(x, p)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     x  2-by-N, one element per column; units: as in the C library comment.
%     p  scalar; units: as in the C library comment.
%
%   Outputs:
%     out  2-by-N; units: as in the C library comment.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('dual_powf', x, p);
end
