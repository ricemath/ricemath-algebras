function [out, varargout] = octonion_nearest_exact(order, num, den)
    % OCTONION_NEAREST_EXACT Integral octonion nearest to the exact point num/den.
    %   out = ricemath.algebras.octonion_nearest_exact(order, num, den)
    %
    %   Inputs (real arrays, converted to double):
    %     order  octonion order, a whole number from 1 to 7 (the choice of the maximal order);
    %       unitless.
    %     num  numerators, 8 whole numbers; unitless.
    %     den  denominators, 8 positive whole numbers; unitless.
    %
    %   Outputs:
    %     8 by 1 doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('octonion_nearest_exact', order, num, den);
end
