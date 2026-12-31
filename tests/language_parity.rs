//! Checks the language gap writer and independent-language merges in disposable trees.

#[cfg(test)]
mod common;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn language_gap_writer_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/check_language_functions.py");
    if !script.is_file() {
        eprintln!("skip: tools/check_language_functions.py is not in this package");
        return;
    }
    for mode in [Some("--self-test"), None] {
        let mut command = Command::new("python3");
        command.arg("-I").arg(&script).current_dir(root);
        if let Some(argument) = mode {
            command.arg(argument);
        }
        let out = command.output().expect("run language parity check");
        assert!(
            out.status.success(),
            "language parity {mode:?} failed:\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git in disposable repository");
    assert!(
        out.status.success(),
        "git {args:?} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("git output is UTF-8")
        .trim()
        .to_owned()
}

#[test]
fn same_function_completed_in_two_languages_merges_without_conflict() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skip: gap merge test: git is absent");
        return;
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("language-gaps-{}-{nonce}", std::process::id()));
    let gaps = root.join("tools/language_gaps");
    fs::create_dir_all(&gaps).expect("create temporary gap directory");
    let head = "# Functions of the C header that this language does not have yet. Write them; add no line.\n";
    for language in ["ada", "go"] {
        fs::write(gaps.join(format!("{language}.txt")), format!("{head}mul\n"))
            .expect("write initial language gap");
    }
    git(&root, &["init", "--quiet"]);
    git(&root, &["add", "tools"]);
    git(
        &root,
        &["commit", "--quiet", "-m", "Two languages lack mul"],
    );
    let initial = git(&root, &["rev-parse", "HEAD"]);
    fs::remove_file(gaps.join("ada.txt")).expect("Ada completes mul");
    git(&root, &["add", "tools"]);
    git(&root, &["commit", "--quiet", "-m", "Ada has mul"]);
    let first = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "--quiet", "--detach", &initial]);
    fs::remove_file(gaps.join("go.txt")).expect("Go completes mul");
    git(&root, &["add", "tools"]);
    git(&root, &["commit", "--quiet", "-m", "Go has mul"]);
    git(&root, &["merge", "--quiet", "--no-edit", &first]);
    assert!(git(&root, &["ls-files", "--unmerged"]).is_empty());
    assert!(!gaps.join("ada.txt").exists());
    assert!(!gaps.join("go.txt").exists());
    fs::remove_dir_all(root).expect("remove disposable test repository");
}
