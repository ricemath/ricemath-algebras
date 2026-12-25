function [out, varargout] = automorphism_from_triple_i64(u)
    % AUTOMORPHISM_FROM_TRIPLE_I64 The automorphism of the octonions of a basic triple, exact.
    %   out = ricemath.algebras.automorphism_from_triple_i64(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 by 3 array of whole numbers: three octonions, one per column; unit u.
    %
    %   Outputs:
    %     8 by 8 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('automorphism_from_triple_i64', u);
end
