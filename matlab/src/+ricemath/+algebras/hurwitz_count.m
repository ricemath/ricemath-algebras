function [out, varargout] = hurwitz_count(n)
    % HURWITZ_COUNT Number of Hurwitz integers of norm n.
    %   out = ricemath.algebras.hurwitz_count(n)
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
        ricemath_algebras_octonion_call('hurwitz_count', n);
end
