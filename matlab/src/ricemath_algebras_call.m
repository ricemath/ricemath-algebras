function [out, err] = ricemath_algebras_call(name, varargin)
    % RICEMATH_ALGEBRAS_CALL Call the MEX gateway of ricemath.algebras.
    %   out = ricemath_algebras_call(name, input1, input2, ...)
    %
    %   Inputs: name is a function name or 'version'; every other input is a real numeric or
    %   logical array and is converted to double (the crate has no single precision forms).
    %   Outputs: out is the result; [out, err] returns C errors as a struct (out empty).
    %   Errors: ricemath:algebras:invalid_input for an input that is not real; the gateway
    %   returns a C status in err; one output throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    args = varargin;
    for k = 1:numel(args)
        if ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error('ricemath:algebras:invalid_input', 'input %d must be a real array', k);
        end
        args{k} = double(args{k});
    end
    [out, err] = ricemath_algebras_mex(name, args{:});
    if nargout < 2 && ~isempty(err)
        error(['ricemath:algebras:', err.kind_name], '%s', err.message);
    end
end
