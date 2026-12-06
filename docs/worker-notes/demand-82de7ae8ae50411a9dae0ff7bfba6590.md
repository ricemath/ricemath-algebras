Continue the retained XLL implementation and resolve the reviewed Wine LoadLibraryW error 126.
Read repository rules and inspect the XLL build, imports, and harness before changing code.
Keep existing acceptance criteria and limit changes to authorized task files and these required notes.
Run focused XLL checks and the full project gate; record evidence and remaining limits here.
The retained gate includes all four XLL steps and skip-path tests; the Windows toolchain and Wine are installed here. Building the existing DLL to reproduce the load failure and inspect its imported libraries.
The focused Windows build succeeds; the full gate is running. The fallback link flags omit libraries required by this Rust version, so reproduction uses the gate's native-static-libs discovery rather than the fallback.
Confirmed the XLL imports libgcc_s_seh-1.dll while the harness does not. Added a failing regression to the existing mocked compiler check, then changed both XLL link commands to -static-libgcc so the C11 TLS runtime ships inside the binaries.
All 61 gate-prerequisite Node tests pass, including the strengthened static-runtime regression and the compiler/target/Wine skip cases. Rebuilt XLL checks are running against the real Windows toolchain and Wine.
The rebuilt XLL no longer imports libgcc_s_seh-1.dll. Wine's initial run hit the sandbox's read-only /run/user runtime directory; rerunning with XDG_RUNTIME_DIR under target/xll to keep runtime state inside the checkout.
The full gate reached Go lint but staticcheck could not write its default cache outside the sandbox. Wine also chooses /run/user/1000 despite XDG_RUNTIME_DIR overrides; investigating the installed launcher, then rerunning with writable cache locations.
