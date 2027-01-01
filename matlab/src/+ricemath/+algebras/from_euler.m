function [out, varargout] = from_euler(angles, order)
    % FROM_EULER The unit quaternion of three Euler angles.
    %   out = ricemath.algebras.from_euler(angles, order)
    %
    %   Inputs (real arrays, converted to double):
    %     angles  3 angles in radians.
    %     order  0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx,
    %            6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.
    %
    %   Outputs:
    %     column of 4 coefficients (w, x, y, z); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('from_euler', angles, order);
end
