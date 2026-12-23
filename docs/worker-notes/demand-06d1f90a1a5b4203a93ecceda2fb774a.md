I will inspect the retained Java packaging implementation and the gate failures.
I will fix missing-command portability and workflow checks within the authorized task paths.
I will preserve acceptance criteria, run focused checks, and run tools/gate.sh before handing back.
Restored the protected prerequisite tests and moved Maven regressions into java/; running the unchanged tests exposes the isolated-checkout failure before fixing gate placement.
The restored tests reproduced three missing-workflow failures. Moved Maven validation after the first real Cargo checks so minimal prerequisite fixtures stay valid; Maven-specific tests run separately with an empty tool PATH.
