function [out, varargout] = is_hurwitz(x)
    % IS_HURWITZ Test whether a quaternion with doubled coordinates is a Hurwitz integer.
    %   out = ricemath.algebras.is_hurwitz(x)
    %
    %   Inputs (real arrays, converted to double):
    %     x  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %
    %   Outputs:
    %     logical; true for a Hurwitz integer.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('is_hurwitz', x);
end
