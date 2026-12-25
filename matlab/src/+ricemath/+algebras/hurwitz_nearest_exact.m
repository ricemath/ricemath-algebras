function [out, varargout] = hurwitz_nearest_exact(p)
    % HURWITZ_NEAREST_EXACT The Hurwitz quaternion nearest to an exact point.
    %   out = ricemath.algebras.hurwitz_nearest_exact(p)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     p  2-by-4 array of fractions (numerators in row 1, positive denominators in row 2; not
    %       doubled); unit u.
    %
    %   Outputs:
    %     column of 4 doubled coordinates; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_nearest_exact', p);
end
