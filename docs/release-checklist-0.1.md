# Release 0.1.0: owner checklist

The release dry run leaves `publish = false` in place. Only the owner performs the
publication steps below. No publish command, tag or push was run for this row.

## Owner commands and expected results

Run from the repository root. Resolve the decisions below before publication.

| Step | Command or action | Expected output or result |
|---|---|---|
| Licence and provenance review | `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md` | MIT OR Apache-2.0, Kevin J. Rice copyright, and the recorded sources; owner confirms notices and provenance are sufficient. |
| Review packaged paths | `cargo package --list --allow-dirty --offline` | Exit 0; source, specs, tests, fixtures, example and required docs present; no credentials or unrelated files. Compare with the result below. |
| Remove publication guard | Edit `Cargo.toml` to remove `publish = false` and its comment; remove the matching guard assertion in `src/lib.rs::tests::version_is_set`; inspect with `git diff -- Cargo.toml src/lib.rs` | Diff removes the publication guard, its comment and its dry-run test assertion; owner reviews and commits the release. |
| Verify final tree | `nice -n 10 tools/gate.sh` | Exit 0; last line `GATE GREEN`. |
| Registry dry run (owner, network available) | `nice -n 10 cargo publish --dry-run --locked -j 2` | Exit 0; package is built and verified; upload is skipped because of dry-run mode. |
| Publish (owner only, after approval) | `nice -n 10 cargo publish --locked -j 2` | Exit 0; registry reports ricemath-algebras 0.1.0 published. |
| Tag the published commit | `git tag -a v0.1.0 -m 'ricemath-algebras 0.1.0'` | Exit 0, normally no output; `git show v0.1.0` identifies the reviewed release commit. |
| Push release commit and tag | `git push origin HEAD` then `git push origin v0.1.0` | Remote confirms the release commit and new tag; the owner uses the authorized branch. |

## crates.io package

The `include` key of `Cargo.toml` limits the package to the Rust crate and its release files.
The gate step `crates.io package: file list and size` fails on a path outside that list, on a
missing required file, on a failing `cargo package --list`, or on an archive over 5000000 bytes.
Its output line on this tree: `crates.io package: 85 files, archive 454856 bytes`.

Extra paths (tuple `EXTRA` of the gate step), each with the test that reads it:

| Path | Read by |
|---|---|
| `PLAN.md` | `tests/sverif.rs` (`include_str!`) |
| `docs/validation-report.json` | `src/lib.rs::tests::version_is_set`, `tests/sverif.rs` |
| `docs/release-checklist-0.1.md` | `src/lib.rs::tests::version_is_set` |
| `docs/guide/` | `tests/doc_examples.rs` (`include_str!`, `read_dir`), `tests/sverif.rs` |
| `docs/sverif/dod.md`, `docs/sverif/report.md` | `tests/sverif.rs` (`include_str!`) |
| `spec/` | `tests/sverif.rs::citation_locators_match_read_field` (`read_dir`) |

`Cargo.lock` is read by `src/lib.rs::tests::version_is_set`; cargo packs it without an entry.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: crate `ricemath-algebras`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-algebras-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository Settings, Environments: create `crates-io` with required reviewers.
3. Later versions: push the tag `v<version>`. `.github/workflows/release.yml` runs the gate,
   compares the tag with `Cargo.toml`, and publishes only a version that crates.io does not list.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`: exit 0 (the packed files build).
- `cargo test --offline` in a copy of `target/package/ricemath-algebras-0.1.0/` outside the
  repository: FAILED. Last line: `error: test failed, to rerun pass `--test doc_examples``.
  The test `readme_and_guide_links_resolve` needs every local link target of `README.md` and
  `docs/guide/*.md` (first missing: `docs/go.md`). Open: add those link targets to `include`
  and `EXTRA`, then run the proof again. The temporary folder was removed.

## Decisions retained from PLAN.md

The five adjustments remain the release scope. The owner decides whether later work needs
new tasks; none of these choices changes the 0.1 design in this dry run.

1. Quaternions are signature `(-1, -1)`. Keep rotation, slerp and Euler-angle helpers in other
   crates; no such helpers in 0.1.
2. General Cayley-Dickson uses gammas in {-1, 0, 1}. Other real gammas, such as 2, need later
   scope and non-integer norm weights.
3. Clifford algebras are excluded. `clifford` was neither read nor run; comparison is an owner
   step, subject to the provenance and licence rules.
4. Exact arithmetic is checked `i64`; overflow gives `Error::NoValue`. Rational and big-integer
   coefficients remain excluded by the owner decision.
5. Elements and outputs are caller-owned slices. Element types with operators remain later work.

Overlap notes: PLAN names `nalgebra`, `quaternion` and `glam` for quaternion rotations, and
`num-dual` for autodiff. This crate's scope is the common signature rule and checked algebra
operations; it adds no rotation API. The plan's claim about maintained no_std coverage of
split/general algebras was not independently rechecked here. Clifford remains verify-only
future scope. No code or documentation from those crates was read for this row.

The complete later list remains: Clifford algebras and comparison with `clifford`; other real
gammas; element types with operators; rational and big-integer coefficients; quaternion
rotations; Moufang loops and other octonion identities; sedenion zero-divisor search; the
Python package in its own repository; calculator pages; C ABI and other languages; and the
platform matrix of the owner decision of 2026-11-28.

Other owner checks retained from PLAN: MSRV 1.85 has no toolchain build (clippy checks
compatibility); CI workflow and the platform matrix need owner action; speed is unmeasured.
The validation report is fixture coverage, not a measurement of every input or platform.
Its example follows the existing matrix tests for `left_mul_matrix` cases `dual_min` and
`split_complex_min`: those fixtures expect `NoValue` although the matrix fits. The example
verifies every column against multiplication before treating those cases as expected errors.
The owner should review this disclosed fixture discrepancy before publication. No fixture
or generator was changed by this release row.

## Dry-run evidence

The VERSION test in `src/lib.rs` checks 0.1.0, release metadata, all 36 README measurements
against the report, and the checklist commands. It was first run against 0.0.0 and failed
as expected. The gate runs it in default and no_std modes and checks the report is current.

Package command: `nice -n 10 cargo package --list --allow-dirty --offline`.
Result: exit 0. Last stdout line: `tools/oracle/mirror.py`.
All seven files currently under `tests/fixtures/` and `docs/` were included; missing: none.
This includes `MANIFEST`, `exact.tsv`, `values.tsv`, `values_f32.tsv`, the validation report,
this checklist and the required worker notes. The package also includes `tests/common/mod.rs`,
all integration tests, `examples/validation_report.rs`, specs, licences and provenance.
Thus no fixture or documentation needed by a test or the example is absent.

Gate command: `nice -n 10 tools/gate.sh`.
Result: exit 0. Last line: `GATE GREEN`.
Fixture integrity, 8 specs / 36 implemented functions, formatting, clippy, lint checks,
default and no_std tests, report comparison, documentation and the installed
`thumbv7em-none-eabihf` no_std target build passed. C checks were skipped because there are
no C files. No publication, tagging or push command was executed.
