function [out, varargout] = hurwitz_div_rem_left(a, b)
    % HURWITZ_DIV_REM_LEFT Division with remainder a = b q + r of Hurwitz integers.
    %   [q, r] = ricemath.algebras.hurwitz_div_rem_left(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %     b  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %
    %   Outputs:
    %     [q, r]: quotient and remainder, each 4 by 1 doubled coordinates.
    %
    %   Errors: a C error throws ricemath:algebras:<kind name> (this function has two results).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_div_rem_left', a, b);
end
