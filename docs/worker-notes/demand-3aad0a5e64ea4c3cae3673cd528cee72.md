I will inspect the existing C API mutation tests and report, then add only missing tests within the authorized file set.
I will validate the listed survivors and timeout without changing production code or fixtures.
I will run focused tests, the workspace tests, and the declared gate, recording any unavailable tooling.
Existing row tests and report are already present; I am checking their claims against the current source and rerunning mutation validation.
Mutation runner initially needed target/ created; first full pass is now running. Existing coverage is intact; I will strengthen negative checks for helper output and detail validation.
Added four negative tests that independently exercise output bits, stale success detail, missing error text, and output preservation in dual_result; focused C API tests run next.
First mutation pass reproduces the unbounded copy_text mutant timeout at line 88; production code remains unchanged. Four added helper rejection tests are now compiled.
Focused validation passed: 34 unit tests, eight mutation integration tests, and both replay tests. New unit tests finish within the 0.11-second unit suite; clippy passes and gate continues.
Diff checks pass. The launcher has captured the test and documentation changes; first full mutation pass and release checks are still running.
Additional no-default-features helper tests are running. No production line has changed; mutation validation remains active and gate has passed C lint.
The no-default-features probe selects zero tests because the existing C API unit module requires std; default-feature unit and integration coverage already passes. Gate has reached workspace tests.
First mutation pass finished; running the required second full pass against the final tests.
Validation continues: initial gate, second mutation pass. No further code changes are needed while these checks run.
Validation continues: initial gate, second mutation pass. No further code changes are needed while these checks run.
Validation continues: initial gate, second mutation pass. No further code changes are needed while these checks run.
Validation continues: initial gate, second mutation pass. No further code changes are needed while these checks run.
Validation continues: initial gate. No further code changes are needed while these checks run.
Validation continues: initial gate. No further code changes are needed while these checks run.
Validation continues: initial gate. No further code changes are needed while these checks run.
Both mutation passes finished; running the final gate after mutation validation.
Validation continues: final gate. No further code changes are needed while these checks run.
Both full mutation passes reproduced 116 mutants: 104 caught, one equivalent fixture survivor, ten unviable, and the known unbounded copy_text timeout. Final tools/gate.sh exited 0 and ended GATE GREEN; all task work is complete.
