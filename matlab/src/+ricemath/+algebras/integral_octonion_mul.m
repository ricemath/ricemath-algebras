function [out, varargout] = integral_octonion_mul(order, a, b)
    % INTEGRAL_OCTONION_MUL Exact product of two integral octonions.
    %   out = ricemath.algebras.integral_octonion_mul(order, a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     a  integral octonion, 8 whole numbers (doubled); unit 1/2 octonion unit.
    %     b  integral octonion, 8 whole numbers (doubled); unit 1/2 octonion unit.
    %
    %   Outputs:
    %     8 by 1 doubled coordinates of a b.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('integral_octonion_mul', order, a, b);
end
