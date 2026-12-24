function [out, err] = ricemath_algebras_exact_call(name, varargin)
    % RICEMATH_ALGEBRAS_EXACT_CALL Call the MEX gateway of the exact, bound and rotation functions.
    %   [out, err] = ricemath_algebras_exact_call(name, input1, input2, ...)
    %
    %   Inputs: name is a function name; every other input is a real numeric array (converted
    %   to double) or, for the big fraction functions, text.
    %   Outputs: out is the result; err is the C error as a struct (out empty) when asked for.
    %   A function with a covariance returns [out, cov] and throws its errors.
    %   Errors: ricemath:algebras:invalid_input for an input that is not real; a C error
    %   throws ricemath:algebras:<kind name> when err is not asked for.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    args = varargin;
    for k = 1:numel(args)
        if ischar(args{k})
            continue
        end
        if ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error('ricemath:algebras:invalid_input', 'input %d must be a real array', k);
        end
        args{k} = double(args{k});
    end
    try
        [out, err] = ricemath_algebras_exact_mex(name, args{:});
    catch ex
        prefix = 'ricemath:algebras:';
        if nargout < 2 || ~strncmp(ex.identifier, prefix, numel(prefix))
            rethrow(ex);
        end
        out = [];
        kind = ex.identifier(numel(prefix) + 1:end);
        err = struct('status', 1, 'kind_name', kind, 'message', ex.message, 'field', '', ...
                     'reason', ex.message, 'set', 0);
    end
    if nargout < 2 && ~isempty(err) && isstruct(err)
        error(['ricemath:algebras:', err.kind_name], '%s', err.message);
    end
end
