function [out, varargout] = hurwitz_nearest(p)
    % HURWITZ_NEAREST Hurwitz integer nearest to a point (binary64).
    %   out = ricemath.algebras.hurwitz_nearest(p)
    %
    %   Inputs (real arrays, converted to double):
    %     p  point, 4 reals; unit of the quaternion unit.
    %
    %   Outputs:
    %     4 by 1 doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_nearest', p);
end
