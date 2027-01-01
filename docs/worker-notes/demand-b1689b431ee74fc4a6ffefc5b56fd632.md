I will resolve the retained number-forms gate conflict and preserve both checks.
I will reproduce the Python buffer-protocol failure and backend surface assertion, then fix their cause.
I will run focused Python tests, generator checks and applicable lint steps; the full gate is reserved for the factory.
The gate part already contains both Python and WebAssembly generator checks with no markers; 95 focused buffer and number-form tests pass. Ruff check and formatting pass. I am checking refurb and the broader native adapter surface next.
Refurb completed with no findings; generator, lint-standard, formatting and workspace clippy checks pass. The mw-test wrapper incorrectly routes named Python files to cargo test, so I will run those same focused selections directly with pytest.
