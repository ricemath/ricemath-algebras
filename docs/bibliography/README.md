# Bibliography register

Every public function shows its sources and its method. The register has these files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`; when they exist `container`, `volume`,
  `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no".
  Publication data do not prove that a work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. Keys: `kind`, `method`
  (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`), `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula,
  algorithm, constants, range or see-also. `kind` is published, textbook, derived, definition, algorithm,
  constants or same-as (`of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation,
  the steps that the code does, the valid range and errors, and the **Definition:** or **Derivation:** or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` (this folder) holds the names at the start; it only gets shorter.

A function is complete when it is `definition` (its section has a **Definition:** line), `derived` (its section has
a full **Derivation:** from stated starting equations), has one ref with a locator and `read` direct or via, or is
same-as a complete function. A work that nobody read has `read: none` and `locator: "missing"`.
A spec citation of a publication has `work: <key>` and its `read` is never more than the register says.

`python3 -I tools/bibliography.py --check` runs in the gate. `--write` makes `works.bib`, `docs/pages/bibliography.md`,
the `# References` part of each rustdoc, the Sources lines of `docs/pages/functions.md` and the counts line of `README.md`.
