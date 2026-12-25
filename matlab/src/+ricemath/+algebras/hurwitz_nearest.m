function [out, varargout] = hurwitz_nearest(p)
    % HURWITZ_NEAREST The Hurwitz quaternion nearest to a float point.
    %   out = ricemath.algebras.hurwitz_nearest(p)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     p  4 finite coordinates (not doubled); unit u.
    %
    %   Outputs:
    %     column of 4 doubled coordinates; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_nearest', p);
end
