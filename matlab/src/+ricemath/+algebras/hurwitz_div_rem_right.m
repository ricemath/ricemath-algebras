function [out, varargout] = hurwitz_div_rem_right(a, b)
    % HURWITZ_DIV_REM_RIGHT Division with remainder of Hurwitz quaternions, a = q b + r.
    %   out = ricemath.algebras.hurwitz_div_rem_right(a, b)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     a  4 doubled coordinates; unit u.
    %     b  4 doubled coordinates, not zero; unit v.
    %
    %   Outputs:
    %     4-by-2 array: quotient q in column 1, remainder r in column 2, with norm(r) < norm(b);
    %       doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_div_rem_right', a, b);
end
