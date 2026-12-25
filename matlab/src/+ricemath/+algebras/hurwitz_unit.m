function [out, varargout] = hurwitz_unit(index)
    % HURWITZ_UNIT The Hurwitz unit with a given index.
    %   out = ricemath.algebras.hurwitz_unit(index)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     index  whole number, 0 to 23; unitless.
    %
    %   Outputs:
    %     column of 4 doubled coordinates; unit 1.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('hurwitz_unit', index);
end
