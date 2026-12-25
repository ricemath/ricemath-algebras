function [out, varargout] = octonion_norm(order, a)
    % OCTONION_NORM Norm of an integral octonion.
    %   out = ricemath.algebras.octonion_norm(order, a)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     a  integral octonion, 8 whole numbers (doubled); unit 1/2 octonion unit.
    %
    %   Outputs:
    %     scalar, the norm as a whole number; unit of the octonion unit squared.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('octonion_norm', order, a);
end
