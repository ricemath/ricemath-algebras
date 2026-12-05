function out = cross7(u, v)
%CROSS7 Seven-dimensional cross product: u, v and out each hold exactly seven doubles; output units are input-product units.
%   out = ricemath.algebras.cross7(u, v)
%
%   Inputs (real arrays, converted to double; broadcast over elements):
%     u  7-by-N, one element per column; units: as in the C library comment.
%     v  7-by-N, one element per column; units: as in the C library comment.
%
%   Outputs:
%     out  7-by-N; units: as in the C library comment.
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('cross7', u, v);
end
