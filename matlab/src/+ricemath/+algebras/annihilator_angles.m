function [out, varargout] = annihilator_angles(v, u)
    % ANNIHILATOR_ANGLES The 4 annihilator angles of two sedenion zero divisors.
    %   out = ricemath.algebras.annihilator_angles(v, u)
    %
    %   Inputs (real arrays, converted to double):
    %     v  zero divisor of dimension 16, 16 reals; unit of the sedenion unit.
    %     u  zero divisor of dimension 16, 16 reals; unit of the sedenion unit.
    %
    %   Outputs:
    %     4 by 1 angles; unit radian.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('annihilator_angles', v, u);
end
