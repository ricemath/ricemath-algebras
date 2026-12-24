function [out, varargout] = quaternion_mul(a, b)
    % QUATERNION_MUL The fast quaternion product.
    %   out = ricemath.algebras.quaternion_mul(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  4 coefficients (w, x, y, z); unit u.
    %     b  4 coefficients; unit v.
    %
    %   Outputs:
    %     column of 4 coefficients; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('quaternion_mul', a, b);
end
