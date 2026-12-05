function [out, varargout] = split_from_polar(rho, phi)
%SPLIT_FROM_POLAR Split-complex number (unitless) from polar `rho` and `phi`; out holds exactly two doubles.
%   out = ricemath.algebras.split_from_polar(rho, phi)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     rho  scalar; units: unitless.
%     phi  scalar; units: unitless.
%
%   Outputs:
%     out  2-by-N; units: unitless.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('split_from_polar', rho, phi);
end
