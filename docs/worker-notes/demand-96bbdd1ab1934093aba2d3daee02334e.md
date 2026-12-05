Will inspect the MATLAB call and fixture replay interfaces, then write failing error-form tests.
Will implement error handling and complete fixture replay within the authorized MATLAB scope.
Will run focused Octave tests and the project gate, recording results and timing.
Error tests fail before implementation because public wrappers accept only one output; expanded the generator and gateway under the packet's owner authorization, and added full replay assertions.
Focused replay executed 3952 rows in 6.46 seconds; identified wire status 100 versus C invalid-length status and gateway rejection of nonfinite powers. Investigating adapter semantics before resolving these differences.
Both error-form tests now pass. Nonfinite powers reach the core and all their rows match. Replay now has exactly 125 remaining differences, all native wire bad_call statuses; requested owner direction because changing the protected Rust result generator is outside scope. Full gate is running.
MATLAB style, lint and metrics and all three MEX C checks pass. The remaining 125 mismatches use status 100 from wasm's wire validator, absent from C; preserving actual C codes prevents literal replay equality without owner clarification.
Generator check and whitespace check pass. Full gate passed default Rust tests, doctests and validation-report comparison and is testing no_std; focused error/unset-variable and existing binding checks are also running.
Focused error forms, missing-variable behavior and all existing MATLAB tests pass in 46.59 seconds. Wrote NEEDS_OWNER.json with two concrete resolutions to the wire/C status conflict; literal replay remains intentionally strict pending the owner decision.
