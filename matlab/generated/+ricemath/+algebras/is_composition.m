function out = is_composition(sig)
%IS_COMPOSITION Tests the composition property of the signature; out receives `int32_t` 0 or 1 (dimensionless).
%   out = ricemath.algebras.is_composition(sig)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%
%   Outputs:
%     out  scalar.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('is_composition', sig);
end
