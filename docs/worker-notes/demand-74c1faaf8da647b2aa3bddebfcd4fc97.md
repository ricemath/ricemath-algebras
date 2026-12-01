Document the 17 specified public functions without changing executable code.
Use repository specs and implementation for ranges, errors, examples, and links.
Verify doctests, rustdoc links, and the declared project gate.
Session rules prohibit reading ~/.codex; use the mandated RTK executable without opening those skill files.
Read the plan and function specs; empty CodeGraph index requires direct source reads. Preparing documentation-only replacements.
Documented all 17 functions with usage, applicable errors, root-import doctests and related links; next run doctests and warnings-as-errors rustdoc.
All 44 doctests passed; cargo doc passed with warnings denied. Running the full offline gate next.
Final: all 17 docs verified for section order, short Usage and preserved summaries; executable source unchanged. All 44 doctests and warnings-as-errors docs passed; tools/gate.sh ended GATE GREEN, including no_std tests and microcontroller build.
