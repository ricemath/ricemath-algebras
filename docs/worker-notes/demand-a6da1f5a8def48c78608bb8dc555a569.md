Resolve the launcher-provided README merge conflict, preserving both sides of the release documentation.
Inspect the merge stages and project gate without changing Git metadata.
Keep the existing plan, fixtures, dependencies and runtime code unchanged.
Run focused conflict checks and the declared project gate before handing back the tree.
Confirmed the README marker check failed, then resolved both conflicts: retained release status and guide links, restored the quick start, and moved the full measurement table under accuracy validation. Next: focused example tests and full gate.
Focused examples and the first gate run exposed duplicate function-table entries: documentation checks require each API name exactly once. The launcher had already cleared the conflict index stages, so preservation was checked by content instead. Next: combine API descriptions and measured ranges into one table, then rerun checks.
Combined both tables into the required six-column index, retaining return values, units, input notes, ranges and all measured counts and bounds. All 13 library tests and five documentation-example tests now pass; the full gate is running.
Complete: tools/gate.sh ended GATE GREEN, including default and no_std tests, documentation examples, validation-report comparison, lints, rustdoc and the microcontroller build. README conflict checks and git diff --check pass; no Git writes or publication performed.
