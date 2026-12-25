function [out, varargout] = annihilator_angles(v, u)
    % ANNIHILATOR_ANGLES The four principal angles between the annihilators of two sedenion zero
    %   divisors.
    %   out = ricemath.algebras.annihilator_angles(v, u)
    %
    %   Inputs (real arrays, converted to double):
    %     v  16 numbers, a sedenion zero divisor; unit u.
    %     u  16 numbers, a sedenion zero divisor; unit v.
    %
    %   Outputs:
    %     4 by 1 angles from smallest to largest, in [0, pi/2]; unit rad.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('annihilator_angles', v, u);
end
