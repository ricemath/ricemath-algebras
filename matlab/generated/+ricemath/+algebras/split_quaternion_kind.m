function out = split_quaternion_kind(q)
%SPLIT_QUATERNION_KIND The kind (`int8_t`, unitless) of split quaternion `q`; `q` holds exactly four doubles.
%   out = ricemath.algebras.split_quaternion_kind(q)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     q  4-by-N, one element per column; units: as in the C library comment.
%
%   Outputs:
%     out  scalar per element; units: as in the C library comment.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('split_quaternion_kind', q);
end
