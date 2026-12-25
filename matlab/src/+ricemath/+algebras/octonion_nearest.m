function [out, varargout] = octonion_nearest(order, p)
    % OCTONION_NEAREST Integral octonion nearest to a point (binary64).
    %   out = ricemath.algebras.octonion_nearest(order, p)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     p  point, 8 reals; unit of the octonion unit.
    %
    %   Outputs:
    %     8 by 1 doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('octonion_nearest', order, p);
end
