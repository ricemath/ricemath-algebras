Plan: swap Ratio for num_core::Fraction in src/exact.rs; add Cargo patch, snapshot checker, tests/core_fraction.rs, docs.
t1: reading done; rewriting src/exact.rs (Fraction from core, Ratio alias), then sed other files, Cargo patch, checker script, tests, docs.
t2: exact.rs rewritten, lib builds. next: fix tests/capi/wasm compile, checker script, core_fraction test, docs
t3: whole workspace builds; running tests (cargo test --all-features), then checker script, tests/core_fraction.rs, docs, AGENTS
t4: fixing page example sync tests (function_page_examples_modules)
t5: all cargo tests + doctests pass. next: checker script, gate hook, core_fraction test, AGENTS/README/CHANGELOG
t6: core_fraction test, checker, gate step, docs done; running clippy and default-feature build
