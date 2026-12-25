function [out, varargout] = triality_identity_holds_i64(u, x, y)
    % TRIALITY_IDENTITY_HOLDS_I64 Test of the triality identity for u, x and y, exact.
    %   out = ricemath.algebras.triality_identity_holds_i64(u, x, y)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 by 1 octonion of whole numbers (e0 to e7); unit u.
    %     x  8 by 1 octonion of whole numbers (e0 to e7); unit v.
    %     y  8 by 1 octonion of whole numbers (e0 to e7); unit w.
    %
    %   Outputs:
    %     scalar 1 or 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('triality_identity_holds_i64', u, x, y);
end
