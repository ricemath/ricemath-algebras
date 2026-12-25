function [out, varargout] = octonion_count(n)
    % OCTONION_COUNT The number of integral octonions of norm n.
    %   out = ricemath.algebras.octonion_count(n)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     n  positive whole number; unit u^2.
    %
    %   Outputs:
    %     scalar count; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('octonion_count', n);
end
