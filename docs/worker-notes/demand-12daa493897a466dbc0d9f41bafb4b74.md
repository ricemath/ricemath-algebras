Inspect retained review findings and identify scope-safe fixes in page checks and Kotlin gate.
Use listed test/page code and exact review evidence to avoid broad edits.
Found the current review failure in php/tests/page.php: it rejected Composer install text despite php/README.md documenting the requested command.
Updated PHP page test to require composer require ricemath/algebras:0.1.2 before source fallback.
PHP syntax passed; page test passed after building local C library. Next inspect exact base/change and run Rust integration check.
Focused Rust release_workflow_text integration test passed: 10 tests.
check_pages self-test passed; diff whitespace check passed. PHP page test passed with local C library.
No unrelated page/gate changes added; finalizing evidence and scope summary.
