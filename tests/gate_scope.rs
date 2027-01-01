//! Runs the self-test of `tools/gate_scope.py`, which checks the rules that leave out the gate
//! steps of the languages a review does not touch. The crate package has no tools/ folder, so
//! the test passes with a message when python3 or the script is not there.

#[cfg(test)]
mod common;

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("skip: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3"
            );
            eprintln!("skip: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("run tools/gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
