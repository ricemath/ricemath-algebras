function out = split_sin(z)
%SPLIT_SIN Split-complex sine (radians) of `z`; `z` and out hold exactly two doubles.
%   out = ricemath.algebras.split_sin(z)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     z  2-by-N, one element per column; units: radians.
%
%   Outputs:
%     out  2-by-N; units: radians.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('split_sin', z);
end
