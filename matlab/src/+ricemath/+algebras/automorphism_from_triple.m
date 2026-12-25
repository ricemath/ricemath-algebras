function [out, varargout] = automorphism_from_triple(u)
    % AUTOMORPHISM_FROM_TRIPLE Automorphism of the octonions from a triple of units.
    %   out = ricemath.algebras.automorphism_from_triple(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  three octonions, 24 reals (one after the other); unit of the octonion unit.
    %
    %   Outputs:
    %     8 by 8 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('automorphism_from_triple', u);
end
