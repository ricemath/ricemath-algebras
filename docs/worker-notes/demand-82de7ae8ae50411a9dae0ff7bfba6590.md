Continue the retained XLL implementation and resolve the reviewed Wine LoadLibraryW error 126.
Read repository rules and inspect the XLL build, imports, and harness before changing code.
Keep existing acceptance criteria and limit changes to authorized task files and these required notes.
Run focused XLL checks and the full project gate; record evidence and remaining limits here.
The retained gate includes all four XLL steps and skip-path tests; the Windows toolchain and Wine are installed here. Building the existing DLL to reproduce the load failure and inspect its imported libraries.
The focused Windows build succeeds; the full gate is running. The fallback link flags omit libraries required by this Rust version, so reproduction uses the gate's native-static-libs discovery rather than the fallback.
Confirmed the XLL imports libgcc_s_seh-1.dll while the harness does not. Added a failing regression to the existing mocked compiler check, then changed both XLL link commands to -static-libgcc so the C11 TLS runtime ships inside the binaries.
All 61 gate-prerequisite Node tests pass, including the strengthened static-runtime regression and the compiler/target/Wine skip cases. Rebuilt XLL checks are running against the real Windows toolchain and Wine.
The rebuilt XLL no longer imports libgcc_s_seh-1.dll. Wine's initial run hit the sandbox's read-only /run/user runtime directory; rerunning with XDG_RUNTIME_DIR under target/xll to keep runtime state inside the checkout.
The full gate reached Go lint but staticcheck could not write its default cache outside the sandbox. Wine also chooses /run/user/1000 despite XDG_RUNTIME_DIR overrides; investigating the installed launcher, then rerunning with writable cache locations.
Real -Werror, clang-tidy and cppcheck XLL steps pass. Wine's installed server hard-codes /run/user/1000/wine and fails with EROFS before loading the harness, including with a fresh prefix and writable TMPDIR/XDG_RUNTIME_DIR. No sandbox or service changes made; full gate rerun uses writable Go caches.
Final change is limited to static libgcc linkage and its regression check (plus required notes). Bash syntax and whitespace checks pass. Awaiting the complete gate rerun to record the final environmental boundary accurately.
Full rerun passed Rust checks and is rebuilding Go checks with writable caches. No further source changes are needed; Wine runtime permissions prevent fresh/kept-prefix harness timing in this sandbox.
- 2026-12-06T16:40:10Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-82de7ae8ae50411a9dae0ff7bfba6590.md, tools/gate.sh.
The full gate remains active; waiting for the remaining language checks. Source changes remain limited to the XLL static runtime link and regression test.
The full gate remains active; waiting for the remaining language checks. Source changes remain limited to the XLL static runtime link and regression test.
- 2026-12-06T16:42:11Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-82de7ae8ae50411a9dae0ff7bfba6590.md, tools/gate.sh.
- 2026-12-06T16:43:11Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-82de7ae8ae50411a9dae0ff7bfba6590.md, tools/gate.sh.
- 2026-12-06T16:44:11Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-82de7ae8ae50411a9dae0ff7bfba6590.md, tools/gate.sh.
- 2026-12-06T16:45:12Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-82de7ae8ae50411a9dae0ff7bfba6590.md, tools/gate.sh.
- 2026-12-06T16:46:12Z launcher: no commit for 60 s; 726 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-82de7ae8ae50411a9dae0ff7bfba6590.md, tools/gate.sh.
