function [out, varargout] = triality_identity_holds(u, x, y)
    % TRIALITY_IDENTITY_HOLDS Test of the triality identity for u, x and y, floats.
    %   out = ricemath.algebras.triality_identity_holds(u, x, y)
    %
    %   Inputs (real arrays, converted to double):
    %     u  8 by 1 octonion (e0 to e7); unit u.
    %     x  8 by 1 octonion (e0 to e7); unit v.
    %     y  8 by 1 octonion (e0 to e7); unit w.
    %
    %   Outputs:
    %     scalar 1 or 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('triality_identity_holds', u, x, y);
end
