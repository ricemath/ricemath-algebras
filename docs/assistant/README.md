# Function descriptions for assistants

`functions.json` describes the plain functions exported by `pyrmathalgebras`, sorted by name.
The installed package contains the identical `assistant.json`; open it with
`importlib.resources.files("pyrmathalgebras").joinpath("assistant.json")`.
Forms with a matching base function are listed on that base, rather than as separate entries.
Integer `_i64` functions remain separate entries because they are separate public functions.
Classes and methods are outside this catalogue.

The parameter tables and examples come from `python/README.md`. The later integral,
zero-divisor, symmetry, large-dimension and rotation additions use `docs/python.md`,
`docs/pages/functions.md` and the corresponding pages under `docs/methods/` and `spec/`.
Sources follow `docs/bibliography/functions.toml`: `definition` denotes a defining rule,
`derivation` denotes a repository method, and a work key denotes a registered reference for the method.
A reference key does not assert that the work was read. These labels do not turn unread
references into read sources or close missing citations.
The bibliography register retains the full citation status. No external source was added.

All algebra examples use pure numbers (unit `1`). Rotation angles use radians (`rad`).
Integral lattice coefficients are doubled coordinates, as documented in `docs/python.md`.
Covariance inputs named `std_dev` are covariance matrices, not lists of standard deviations.
Each matrix is flattened by rows, and its entries have the square of the input unit.

Most functions return a JSON number, array, Boolean or null. Exact fractions are rational
strings, as in the Python guide. For functions with a caller-owned `out` buffer, the example
result records both `return` and `out`, so checking an example checks the computed output
rather than only a successful return of `None`. Tuple results become arrays; arrays returned
when NumPy is present use the same JSON representation as lists without NumPy.

To refresh examples and the installed copy after reviewing a documentation change:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathalgebras --write
```

Review each result against the function page. Run the tool without options to check all
examples and the first three search results for each question in `questions.tsv`.
`--self-test` checks that an omitted function, a false result and an unmatched question fail.
`tools/gate.d/63-assistant.sh` runs these checks against the source package and the installed
wheel, including the resource check in `tests/assistant.mjs`.
