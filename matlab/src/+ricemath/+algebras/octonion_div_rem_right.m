function [out, varargout] = octonion_div_rem_right(order, a, b)
    % OCTONION_DIV_REM_RIGHT Division with remainder a = q b + r of integral octonions.
    %   [q, r] = ricemath.algebras.octonion_div_rem_right(order, a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     a  integral octonion, 8 whole numbers (doubled); unit 1/2 octonion unit.
    %     b  integral octonion, 8 whole numbers (doubled); unit 1/2 octonion unit.
    %
    %   Outputs:
    %     [q, r]: quotient and remainder, each 8 by 1 doubled coordinates; the norm of r is below
    %       the norm of b.
    %
    %   Errors: a C error throws ricemath:algebras:<kind name> (this function has two results).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('octonion_div_rem_right', order, a, b);
end
