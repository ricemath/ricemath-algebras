function [out, varargout] = octonion_unit(order, index)
    % OCTONION_UNIT Unit of the maximal order with the given index.
    %   out = ricemath.algebras.octonion_unit(order, index)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     index  index, a whole number; unitless.
    %
    %   Outputs:
    %     8 by 1 doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('octonion_unit', order, index);
end
