start: check which of nine fns exist in wasm/excel/ada/go; write missing
ada has 6 fns untested, docs stale; plan: add Ada fixture test for 6, fix docs/ada.md; 3 _u fns in Ada need reason
wrote ada/tests/exact_division_tests; building
ada: exact_division tests pass (39 ok). now writing ada Uncertain_Division generic pkg (div_right_u, div_left_u, evaluate_u)
wrote ada uncertain_division pkg + tests; building
done: ada exact+uncertain pkgs tested (42 AUnit ok), docs/changelog updated; wasm/excel/go already had all nine
