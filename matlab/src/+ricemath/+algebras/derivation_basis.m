function [out, varargout] = derivation_basis()
    % DERIVATION_BASIS Basis of the 14 derivations of the octonions, floats.
    %   out = ricemath.algebras.derivation_basis()
    %
    %   Inputs: none.
    %
    %   Outputs:
    %     8 by 8 by 14 array; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('derivation_basis');
end
