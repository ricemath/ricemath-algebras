Add C ABI fixture replay with independent core buffers and explicit error codes.
Cover concurrent calls against serial results, with no timing dependencies.
Prove wrong binding detection, then run focused tests and the project gate.
Only replay tests and this required worker record are planned changes.
Read ABI wrappers and fixture readers; C exports are f64 only, so replay uses f64 core on each file input.
CodeGraph status points to checkout but index has zero symbols; direct reads needed. Building shared dispatch table next.
- 2026-12-03T13:29:57Z launcher: no commit for 60 s; 723 s elapsed. Files changed so far: docs/worker-notes/demand-459a20fb94f241eba8a4a0af831fb96f.md.
