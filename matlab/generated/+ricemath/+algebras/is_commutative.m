function out = is_commutative(sig)
%IS_COMMUTATIVE Tests commutativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).
%   out = ricemath.algebras.is_commutative(sig)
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
  out = ricemath_algebras_call('is_commutative', sig);
end
