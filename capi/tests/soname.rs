//! Checks on Linux that the shared C library has the SONAME lib<name>.so and that a program linked
//! with its full path records only the short name, so that it does not keep the build folder.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_algebras_capi.so";

fn shared_library() -> PathBuf {
    // Given the build of this crate, when the test runs, then the shared library is in the target folder.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let debug = root.join("target/debug").join(SHORT_NAME);
    let release = root.join("target/release").join(SHORT_NAME);
    if debug.exists() { debug } else { release }
}

fn readelf_dynamic(path: &Path) -> String {
    // Given readelf on the path, when it runs, then its text output is returned; when it cannot run, the text is empty and the assertions fail.
    match Command::new("readelf").arg("-d").arg(path).output() {
        Ok(output) => String::from_utf8_lossy(&output.stdout).into_owned(),
        Err(_) => String::new(),
    }
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split_once("Shared library: [").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split_once(']').map(|(name, _)| name.to_string()))
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    // Given a Linux build of the shared library, when readelf reads its dynamic section,
    // then the SONAME is libricemath_algebras_capi.so.
    let lib = shared_library();
    assert!(
        lib.exists(),
        "run `cargo build -p ricemath-algebras-capi --offline` first: {}",
        lib.display()
    );
    let dynamic = readelf_dynamic(&lib);
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split_once("Library soname: [").map(|(_, rest)| rest))
        .and_then(|rest| rest.split_once(']').map(|(name, _)| name.to_string()));
    assert_eq!(soname.as_deref(), Some(SHORT_NAME));
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() {
    // Given a small C program, when it is linked with the full path of the shared library,
    // then its NEEDED list has the short name and not the path.
    let lib = shared_library();
    assert!(
        lib.exists(),
        "run `cargo build -p ricemath-algebras-capi --offline` first: {}",
        lib.display()
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::temp_dir().join(format!("soname-check-{}", std::process::id()));
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(root.join("include"))
        .arg(root.join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&out)
        .status()
        .is_ok_and(|status| status.success());
    assert!(status, "the smoke program must link");
    let needed = needed_names(&readelf_dynamic(&out));
    let _ = std::fs::remove_file(&out);
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
