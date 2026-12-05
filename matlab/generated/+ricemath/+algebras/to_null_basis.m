function [out, varargout] = to_null_basis(z)
%TO_NULL_BASIS Null-basis coordinates (unitless) of `z`; `z` and out hold exactly two doubles.
%   out = ricemath.algebras.to_null_basis(z)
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
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('to_null_basis', z);
end
