I will inspect the retained archive-header implementation and its tests at the declared base.
I will fix only packet-scoped workflow, documentation, and test defects.
I will run focused Rust tests and relevant gate checks, not the full gate due to time limit.
The failing tests ran inside the unpacked package, which omits workflow and C header files; checkout-only tests now skip there. Focused archive tests pass (6/6), formatting passes, and Cargo.toml remains unchanged. Full gate was skipped as directed because its recorded runtime exceeds session budget; launcher will run it.
Final check: focused Rust test and formatting pass; archive workflow and documentation already match all three public headers.
