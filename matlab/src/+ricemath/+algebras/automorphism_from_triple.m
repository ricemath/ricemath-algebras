function [out, varargout] = automorphism_from_triple(u)
    % AUTOMORPHISM_FROM_TRIPLE The automorphism of the octonions of a basic triple, floats.
    %   out = ricemath.algebras.automorphism_from_triple(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 by 3 array: three octonions, one per column; unit u.
    %
    %   Outputs:
    %     8 by 8 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('automorphism_from_triple', u);
end
