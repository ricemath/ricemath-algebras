I will inspect PLAN.md and the C API test/workflow files named by this task.
I will make target discovery honor CARGO_TARGET_DIR and handle musl shared-library absence as specified.
I will check the workflow ordering and inspect neighboring tests for hard-coded target paths.
I will run focused formatting, clippy, and C API test checks; the packet forbids the full gate here.
The SONAME helpers now resolve artifacts from CARGO_TARGET_DIR and retain the repository target fallback; musl skips only when a static archive exists without the shared object.
The Alpine workflow already builds the C API release library before running tests, and release_ci_package tests cover the ordering; no workflow edit was needed.
Focused checks passed: formatting, C API clippy, release build and SONAME tests with CARGO_TARGET_DIR=/tmp/target, and workflow package tests. Next I am recording final diff status.
Finished with focused checks green; the full tools/gate.sh was not run because the task packet forbids it in this session.
