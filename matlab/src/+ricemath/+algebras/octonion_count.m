function [out, varargout] = octonion_count(n)
    % OCTONION_COUNT Number of integral octonions of norm n.
    %   out = ricemath.algebras.octonion_count(n)
    %
    %   Inputs (real arrays, converted to double):
    %     n  norm, a whole number; unitless.
    %
    %   Outputs:
    %     scalar count; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('octonion_count', n);
end
