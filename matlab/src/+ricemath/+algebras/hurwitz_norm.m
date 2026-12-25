function [out, varargout] = hurwitz_norm(a)
    % HURWITZ_NORM The norm of a Hurwitz quaternion.
    %   out = ricemath.algebras.hurwitz_norm(a)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     a  4 doubled coordinates of a Hurwitz quaternion; unit u.
    %
    %   Outputs:
    %     scalar, the whole-number norm; unit u^2.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_norm', a);
end
