function [out, defect] = exp_derivation(d)
    % EXP_DERIVATION The exponential of a derivation of the octonions and its defect.
    %   [out, defect] = ricemath.algebras.exp_derivation(d)
    %
    %   Inputs (real arrays, converted to double):
    %     d  8 by 8 derivation matrix; unit u.
    %
    %   Outputs:
    %     [m, defect]: 8 by 8 automorphism and the scalar defect; unit u.
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, defect] = ricemath_algebras_exact_call('exp_derivation', d);
end
