function [out, varargout] = automorphism_from_triple_i64(u)
    % AUTOMORPHISM_FROM_TRIPLE_I64 Exact automorphism from a triple of integer units.
    %   out = ricemath.algebras.automorphism_from_triple_i64(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  three octonions, 24 whole numbers.
    %
    %   Outputs:
    %     8 by 8 matrix of whole numbers.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('automorphism_from_triple_i64', u);
end
