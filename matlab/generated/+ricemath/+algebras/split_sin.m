function [out, varargout] = split_sin(z)
%SPLIT_SIN Split-complex sine (radians) of `z`; `z` and out hold exactly two doubles.
%   out = ricemath.algebras.split_sin(z)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     z  2-by-N, one element per column; units: radians.
%
%   Outputs:
%     out  2-by-N; units: radians.
%
%   Errors: one output throws; [out, err] returns C error details or empty err.
%
%   Copyright (c) 2026 Kevin J. Rice
  [out, varargout{1:nargout - 1}] = ricemath_algebras_call('split_sin', z);
end
