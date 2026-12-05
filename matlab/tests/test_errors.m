function test_errors()
    % TEST_ERRORS Both output forms preserve C status and Rust error text.
    %   Run the Given/When/Then assertions below with run_tests.m.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input and no-value cases, both forms preserve the C details.
%! calls = {@() ricemath.algebras.cd_conj(-1, [NaN, 0]), ...
%!          @() ricemath.algebras.dual_sqrt([-1; 1])};
%! kinds = {'invalid_input', 'no_value'};
%! messages = {'invalid input a: a coefficient is NaN or infinite', ...
%!             'no value: the derivative does not exist or the power is not real'};
%! fields = {'a', ''};
%! codes = [769, 2];
%! for k = 1:numel(calls)
%!   [out, err] = calls{k}();
%!   assert(isempty(out));
%!   assert(err.status, codes(k));
%!   assert(err.kind_name, kinds{k});
%!   assert(err.field, fields{k});
%!   assert(err.message, messages{k});
%!   assert(err.set, 0);
%!   assert(~isfield(err, 'expected'));
%!   caught = false;
%!   try
%!     out = calls{k}();
%!   catch ex
%!     caught = true;
%!     assert(ex.identifier, ['ricemath:algebras:', kinds{k}]);
%!     assert(ex.message, messages{k});
%!   end
%!   assert(caught);
%! end

%!test
%! % Given a successful call, the second output is empty and the first is unchanged.
%! [out, err] = ricemath.algebras.dual_sqrt([4; 1]);
%! assert(out, [2; 0.25]);
%! assert(isempty(err));
