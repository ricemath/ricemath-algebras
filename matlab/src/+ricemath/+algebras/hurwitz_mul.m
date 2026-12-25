function [out, varargout] = hurwitz_mul(a, b)
    % HURWITZ_MUL The product of two Hurwitz quaternions.
    %   out = ricemath.algebras.hurwitz_mul(a, b)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     a  4 doubled coordinates of a Hurwitz quaternion; unit u.
    %     b  4 doubled coordinates of a Hurwitz quaternion; unit v.
    %
    %   Outputs:
    %     column of 4 doubled coordinates; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_mul', a, b);
end
