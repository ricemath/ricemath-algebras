I will inspect the repository plan, provenance, and existing XLL implementation before changing the authorized files.
I will preserve the existing branch and shared APIs, and use the harness to verify registration and error mapping.
I will run focused XLL checks followed by tools/gate.sh and record tool availability and results here.
The existing prerequisite suite failed on the XLL skip allowlist; added executable missing-compiler, missing-target and missing-Wine regression cases before rerunning it.
All 61 prerequisite regressions pass, including three executable XLL skip cases. The full offline gate is running; existing XLL ABI, registration, four UDFs and harness are already present.
The full gate has passed prerequisite, fixture, spec and lint checks and is building the Rust tests. I am checking the existing XLL metadata against the Office.js names and help before final XLL validation.
The Office.js IDs match all four XLL registrations, and XLL help includes their descriptions and units. The pending Wine run starts with no existing target/xll/wine prefix; all core Rust workspace tests have passed so far.
The gate passed no_std host tests, rustdoc and the microcontroller build. I will run the XLL block directly now to expose Windows-specific failures and measure a fresh Wine prefix before the full gate reaches its retained-prefix run.
The full gate stopped at Go staticcheck because its default home cache is read-only in this sandbox; rerunning with XDG_CACHE_HOME under target/, without altering gate steps. The focused XLL cross build is running.
The focused XLL build passed GCC -Werror, clang-tidy and cppcheck. Wine could not create its server socket under read-only /run/user/1000; retrying with XDG_RUNTIME_DIR under target/xll/runtime and a fresh test prefix.
Wine still selects /run/user/1000 despite XDG_RUNTIME_DIR. Checking an isolated user/mount namespace as an environment-only workaround; no XLL build or lint errors were reported.
User and mount namespaces are unavailable, so Wine cannot be redirected safely in this sandbox. The full gate continues with the writable cache; Windows compilation and lint already passed, and runtime harness timing remains blocked by the host socket directory.
The cache-adjusted gate has passed Go lint, race tests and benchmarks and is running the Go cross builds. The final diff is limited to the authorized prerequisite test file and required worker notes; all 61 Node tests pass.
The full gate passed Go cross builds, Perl checks, C smoke and examples, and WebAssembly build/type checks. No repository defect beyond the fixed XLL skip regression has appeared.
- 2026-12-06T15:56:39Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-5a5006b74e914eaab0f62e5fe9af8e06.md.
The full gate passed 3311 Python package tests, MATLAB generation/style/lint/metrics and gateway C lint; it is running the Octave replay and remaining Excel/XLL checks.
