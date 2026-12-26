function [out, varargout] = left_determinant(v)
    % LEFT_DETERMINANT The exact determinant of the left multiplication matrix of a sedenion.
    %   out = ricemath.algebras.left_determinant(v)
    %
    %   Inputs (real arrays, converted to double):
    %     v  2 by 16 array of fractions (numerators in row 1, denominators in row 2); unit u.
    %
    %   Outputs:
    %     2 by 1 fraction; unit u^16.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('left_determinant', v);
end
