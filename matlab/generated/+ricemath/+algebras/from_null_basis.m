function out = from_null_basis(p)
%FROM_NULL_BASIS Split-complex number (unitless) of null-basis coordinates `p`; `p` and out hold exactly two doubles.
%   out = ricemath.algebras.from_null_basis(p)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     p  2-by-N, one element per column; units: unitless.
%
%   Outputs:
%     out  2-by-N; units: unitless.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('from_null_basis', p);
end
