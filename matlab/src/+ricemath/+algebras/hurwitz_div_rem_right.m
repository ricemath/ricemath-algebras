function [out, varargout] = hurwitz_div_rem_right(a, b)
    % HURWITZ_DIV_REM_RIGHT Division with remainder a = q b + r of Hurwitz integers.
    %   [q, r] = ricemath.algebras.hurwitz_div_rem_right(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %     b  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %
    %   Outputs:
    %     [q, r]: quotient and remainder, each 4 by 1 doubled coordinates; the norm of r is below
    %       the norm of b.
    %
    %   Errors: a C error throws ricemath:algebras:<kind name> (this function has two results).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_div_rem_right', a, b);
end
