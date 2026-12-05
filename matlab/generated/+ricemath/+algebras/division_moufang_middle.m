function out = division_moufang_middle(sig, x1, x2, x3)
%DIVISION_MOUFANG_MIDDLE The middle Moufang defect (unitless).
%   out = ricemath.algebras.division_moufang_middle(sig, x1, x2, x3)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%     x1  element coefficients, real part first; units: as in the C library comment.
%     x2  element coefficients, real part first; units: as in the C library comment.
%     x3  element coefficients, real part first; units: as in the C library comment.
%
%   Outputs:
%     out  column vector of 2^numel(sig) coefficients.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('division_moufang_middle', sig, x1, x2, x3);
end
