Continue the retained XLL implementation and resolve the reviewed Wine LoadLibraryW error 126.
Read repository rules and inspect the XLL build, imports, and harness before changing code.
Keep existing acceptance criteria and limit changes to authorized task files and these required notes.
Run focused XLL checks and the full project gate; record evidence and remaining limits here.
The retained gate includes all four XLL steps and skip-path tests; the Windows toolchain and Wine are installed here. Building the existing DLL to reproduce the load failure and inspect its imported libraries.
