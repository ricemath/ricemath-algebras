function out = split_polar(z)
%SPLIT_POLAR Hyperbolic polar form `[rho, phi]` (unitless) of `z`; `z` and out hold exactly two doubles.
%   out = ricemath.algebras.split_polar(z)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     z  2-by-N, one element per column; units: unitless.
%
%   Outputs:
%     out  2-by-N; units: unitless.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('split_polar', z);
end
