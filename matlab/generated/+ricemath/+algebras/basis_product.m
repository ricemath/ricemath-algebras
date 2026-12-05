function out = basis_product(sig, x1, x2)
%BASIS_PRODUCT The sign (-1 or 1, unitless) and the index (unitless) of the basis product `e_i e_j` of the signature of `gammas_len` gamma values.
%   out = ricemath.algebras.basis_product(sig, x1, x2)
%
%   Inputs (real vectors, converted to double; an empty vector is allowed):
%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.
%     x1  scalar; units: as in the C library comment.
%     x2  scalar; units: as in the C library comment.
%
%   Outputs:
%     out  column vector [sign; index].
%
%   Errors: ricemath:algebras:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('basis_product', sig, x1, x2);
end
