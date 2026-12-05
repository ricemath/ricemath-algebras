function out = division_inverse(sig, x1)
%DIVISION_INVERSE The inverse (unitless) of `a`.
%   out = ricemath.algebras.division_inverse(sig, x1)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%     x1  element coefficients, real part first; units: as in the C library comment.
%
%   Outputs:
%     out  column vector of 2^numel(sig) coefficients.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('division_inverse', sig, x1);
end
