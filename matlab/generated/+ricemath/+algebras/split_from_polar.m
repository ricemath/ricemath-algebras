function out = split_from_polar(rho, phi)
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
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('split_from_polar', rho, phi);
end
