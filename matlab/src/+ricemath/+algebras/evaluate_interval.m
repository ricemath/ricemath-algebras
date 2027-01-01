function [out, varargout] = evaluate_interval(sig, steps, inputs, input_count)
    % EVALUATE_INTERVAL Evaluate a postfix expression over intervals.
    %   out = ricemath.algebras.evaluate_interval(sig, steps, inputs, input_count)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     steps  column of step codes (see check_expression).
    %     inputs  2 by (input_count * 2^n) array: one column for each interval.
    %     input_count  number of inputs.
    %
    %   Outputs:
    %     2 by 2^n array of intervals; no value when an inverse has a norm interval that holds 0.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_exact_call('evaluate_interval', sig, steps, inputs, input_count);
end
