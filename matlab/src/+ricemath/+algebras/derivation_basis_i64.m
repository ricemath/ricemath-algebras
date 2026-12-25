function [out, varargout] = derivation_basis_i64()
    % DERIVATION_BASIS_I64 Exact basis of the 14 derivations (integer matrices).
    %   out = ricemath.algebras.derivation_basis_i64()
    %
    %   Inputs: none.
    %
    %   Outputs:
    %     8 by 8 by 14 array of whole numbers.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('derivation_basis_i64');
end
