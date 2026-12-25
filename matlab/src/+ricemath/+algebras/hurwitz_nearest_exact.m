function [out, varargout] = hurwitz_nearest_exact(num, den)
    % HURWITZ_NEAREST_EXACT Hurwitz integer nearest to the exact point num/den.
    %   out = ricemath.algebras.hurwitz_nearest_exact(num, den)
    %
    %   Inputs (real arrays, converted to double):
    %     num  numerators, 4 whole numbers; unitless.
    %     den  denominators, 4 positive whole numbers; unitless.
    %
    %   Outputs:
    %     4 by 1 doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_nearest_exact', num, den);
end
