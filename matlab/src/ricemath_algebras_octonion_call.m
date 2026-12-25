function [out, varargout] = ricemath_algebras_octonion_call(name, varargin)
    % RICEMATH_ALGEBRAS_OCTONION_CALL Call the MEX gateway of the integral octonion functions.
    %   [out, err] = ricemath_algebras_octonion_call(name, input1, input2, ...)
    %
    %   Inputs: name is a function name; every other input is a real numeric or logical array
    %   (converted to double). A side input may be the text 'left' or 'right'.
    %   Outputs: out is the result; a second output is the C error as a struct (out empty) for a
    %   function with one result, or the second result for a function with two results.
    %   Errors: ricemath:algebras:invalid_input for an input that is not real; a C error throws
    %   ricemath:algebras:<kind name> when no error output is asked for.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    args = varargin;
    for k = 1:numel(args)
        if ischar(args{k})
            args{k} = side_code(args{k});
        elseif ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error('ricemath:algebras:invalid_input', 'input %d must be a real array', k);
        else
            args{k} = double(args{k});
        end
    end
    [out, varargout{1:nargout - 1}] = ricemath_algebras_octonion_mex(name, args{:});
end

function code = side_code(text)
    % The side as the code of the C library: 0 left, 1 right.
    switch text
        case 'left'
            code = 0;
        case 'right'
            code = 1;
        otherwise
            error('ricemath:algebras:invalid_input', 'a side is ''left'' or ''right''');
    end
end
