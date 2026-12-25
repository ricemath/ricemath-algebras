function [out, varargout] = is_hurwitz(x)
    % IS_HURWITZ Test whether four doubled coordinates are a Hurwitz quaternion.
    %   out = ricemath.algebras.is_hurwitz(x)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     x  4 doubled coordinates (1/2 is stored as 1), all even or all odd; unit u.
    %
    %   Outputs:
    %     0 or 1 (scalar); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('is_hurwitz', x);
end
