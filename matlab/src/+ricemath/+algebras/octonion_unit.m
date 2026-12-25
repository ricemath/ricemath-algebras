function [out, varargout] = octonion_unit(order, index)
    % OCTONION_UNIT The integral octonion unit of an order with a given index.
    %   out = ricemath.algebras.octonion_unit(order, index)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     index  whole number, 0 up to the unit count minus 1; unitless.
    %
    %   Outputs:
    %     column of 8 doubled coordinates; unit 1.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('octonion_unit', order, index);
end
