function [out, varargout] = hurwitz_norm(a)
    % HURWITZ_NORM Norm of a Hurwitz integer.
    %   out = ricemath.algebras.hurwitz_norm(a)
    %
    %   Inputs (real arrays, converted to double):
    %     a  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %
    %   Outputs:
    %     scalar, the norm as a whole number; unit of the quaternion unit squared.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_norm', a);
end
