function test_replay()
    % TEST_REPLAY Compare every native Rust result with the public MATLAB wrapper.
    %   Run by run_tests.m; RICEMATH_ALGEBRAS_RESULTS names the Rust results file.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ALGEBRAS_RESULTS');
    assert(~isempty(path), 'RICEMATH_ALGEBRAS_RESULTS must name the Rust results file');
    lines = strsplit(fileread(path), char(10));
    names = ricemath_algebras_mex('functions');
    seen = {};
    rows = 0;
    differences = 0;
    count = -1;
    for line = 1:numel(lines)
        if isempty(lines{line})
            continue
        end
        if strncmp(lines{line}, 'END ', 4)
            assert(count == -1, 'duplicate END');
            count = str2double(lines{line}(5:end));
            continue
        end
        fields = strsplit(lines{line}, char(9));
        assert(count == -1 && numel(fields) == 9 && strcmp(fields{1}, 'R'), ...
               sprintf('malformed Rust results line %d', line));
        rows = rows + 1;
        number = str2double(fields{3});
        name = wrapper_name(number, fields{4});
        seen{end + 1} = name;
        try
            args = wrapper_args(number, decode_hex(fields{6}));
            [out, err] = feval(['ricemath.algebras.', name], args{:});
            same = matches_row(number, out, err, fields);
        catch ex
            same = false;
            printf('line %d %s raised %s\n', line, name, ex.message);
        end
        if ~same
            differences = differences + 1;
            if differences <= 10
                printf('difference: line %d %s (%s %s)\n', line, name, fields{2}, fields{5});
            end
        end
    end
    printf('MATLAB replay: %d rows, %d functions, %d differences\n', ...
           rows, numel(unique(seen)), differences);
    assert(rows, count, 'row count differs from END');
    assert(sort(unique(seen)), sort(names), 'a bound function has no replay row');
    assert(differences, 0, 'Rust fixture replay differs');
end

function name = wrapper_name(number, name)
    % The fixture names omit the module prefixes on the elementary element calls.
    if any(number == [1, 2, 11])
        name = ['cd_', name];
    elseif number >= 3 && number <= 10
        name = ['division_', name];
    end
end

function values = decode_hex(text)
    % A dash is an absent list, including the result list of an error.
    values = [];
    if ~strcmp(text, '-')
        values = hex2num(char(strsplit(text, ',')));
    end
end

function args = wrapper_args(number, slots)
    % Undo the Rust wire lengths, keeping the public wrapper's vector arguments.
    args = {};
    if number < 12 || any(number == [28:36, 38:44])
        n = slots(1);
        args = {slots(2:1 + n).'};
        slots = slots(2 + n:end);
    end
    if any(number == [0, 53])
        args = [args, {slots(1), slots(2)}];
    elseif number == 38 || any(number == 40:44)
        return
    elseif any(number == [1, 4:10, 30, 39])
        while ~isempty(slots)
            n = slots(1);
            args{end + 1} = slots(2:1 + n);
            slots = slots(2 + n:end);
            if number == 30 || numel(args) == 3 || any(number == 7:10) && numel(args) == 3
                args{end + 1} = slots;
                break
            end
        end
    elseif number == 20
        args = {slots(1:2), slots(3)};
    elseif number == 37
        args = {slots(1:7), slots(8:14)};
    else
        args{end + 1} = slots;
    end
end

function same = matches_row(number, out, err, fields)
    % Compare binary64 encodings, including signed zero and NaN payloads.
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
    elseif number == 38
        capacity = 4;
        out = [numel(out) / 6; out(1:min(numel(out), capacity * 6))];
    end
    expected = decode_hex(fields{7});
    same = status == str2double(fields{8}) && strcmp(field, fields{9}) && ...
           isequal(typecast(out(:), 'uint64'), typecast(expected(:), 'uint64'));
end

%!test
%! % Given native results, every R line matches and END and function coverage agree.
%! test_replay();

%!test
%! % Given no results variable, replay fails with the name needed to repair the environment.
%! previous = getenv('RICEMATH_ALGEBRAS_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_ALGEBRAS_RESULTS', previous));
%! setenv('RICEMATH_ALGEBRAS_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_ALGEBRAS_RESULTS');
