function [out, varargout] = split_polar(z)
%SPLIT_POLAR Hyperbolic polar form `[rho, phi]` (unitless) of `z`; `z` and out hold exactly two doubles.
%   out = ricemath.algebras.split_polar(z)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     z  2-by-N, one element per column; units: unitless.
%
%   Outputs:
%     out  2-by-N; units: unitless.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('split_polar', z);
end
