Continue the existing lint standard implementation and preserve its acceptance criteria.
Read the project plan and lint gate before changing code.
Investigate the retained concurrent golangci-lint failure and make a focused correction if needed.
Verify the lint checker and run tools/gate.sh with the required CPU limits.
Confirmed the installed golangci-lint supports serial runners; a focused command harness reproduced exit 3 without that flag. Added lock serialization to the gate without changing lint checks or baselines; lint checker self-test passes.
