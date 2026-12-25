function [out, varargout] = hurwitz_mul(a, b)
    % HURWITZ_MUL Exact product of two Hurwitz integers.
    %   out = ricemath.algebras.hurwitz_mul(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %     b  Hurwitz integer, 4 whole numbers (doubled: 1/2 is 1); unit 1/2 quaternion unit.
    %
    %   Outputs:
    %     4 by 1 doubled coordinates of a b; unit 1/2 of the quaternion unit.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('hurwitz_mul', a, b);
end
