function [out, varargout] = is_commutative(sig)
%IS_COMMUTATIVE Tests commutativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).
%   out = ricemath.algebras.is_commutative(sig)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%
%   Outputs:
%     out  scalar.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('is_commutative', sig);
end
