function [out, varargout] = is_integral_octonion(order, x)
    % IS_INTEGRAL_OCTONION Test whether an octonion with doubled coordinates is in the chosen
    %       maximal order.
    %   out = ricemath.algebras.is_integral_octonion(order, x)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     x  integral octonion, 8 whole numbers (doubled); unit 1/2 octonion unit.
    %
    %   Outputs:
    %     logical; true for an element of the order.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('is_integral_octonion', order, x);
end
