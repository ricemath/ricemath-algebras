function [out, varargout] = check_expression(steps, input_count)
    % CHECK_EXPRESSION Check the steps of an expression and return its stack size.
    %   out = ricemath.algebras.check_expression(steps, input_count)
    %
    %   Inputs (real arrays, converted to double):
    %     steps  column of step codes: k >= 0 is input k;
    %            -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv.
    %     input_count  number of inputs, a whole number.
    %
    %   Outputs:
    %     scalar stack size in elements; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_exact_call('check_expression', steps, input_count);
end
