function [out, varargout] = hurwitz_unit(index)
    % HURWITZ_UNIT Hurwitz unit with the given index (0 to 23).
    %   out = ricemath.algebras.hurwitz_unit(index)
    %
    %   Inputs (real arrays, converted to double):
    %     index  index, a whole number; unitless.
    %
    %   Outputs:
    %     4 by 1 doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_unit', index);
end
