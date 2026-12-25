function [out, varargout] = annihilator_float_in(sig, side, v)
    % ANNIHILATOR_FLOAT_IN Float orthonormal basis of the annihilator of v.
    %   out = ricemath.algebras.annihilator_float_in(sig, side, v)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  gamma list, each -1, 0 or 1, at most 6 entries (dimension 2^length); unitless.
    %     side  0 (left: v w = 0) or 1 (right: w v = 0); unitless.
    %     v  2^length(sig) finite numbers; unit u.
    %
    %   Outputs:
    %     matrix of 2^length(sig) rows, one orthonormal basis vector per column; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('annihilator_float_in', sig, side, v);
end
