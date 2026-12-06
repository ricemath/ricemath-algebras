function [out, varargout] = division_associator(sig, x1, x2, x3)
%DIVISION_ASSOCIATOR The associator `(a b) c - a (b c)` (unitless).
%   out = ricemath.algebras.division_associator(sig, x1, x2, x3)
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
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('division_associator', sig, x1, x2, x3);
end
