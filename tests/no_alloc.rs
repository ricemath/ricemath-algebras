//! Without the feature `exact` the crate allocates nothing: only src/big/ uses `alloc`, and
//! `default` does not enable it.

use std::fs;
use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn given_the_default_features_when_the_sources_are_scanned_then_nothing_allocates() {
    let manifest = fs::read_to_string("Cargo.toml").unwrap();
    let default = manifest.lines().find(|l| l.starts_with("default")).unwrap();
    assert!(!default.contains("exact"), "default must not enable exact");
    assert!(manifest.lines().any(|l| l.trim() == "exact = []"));
    let mut files = Vec::new();
    sources(Path::new("src"), &mut files);
    let words = [
        "alloc::", "vec!", "Vec<", "Vec::", "Box<", "String::", "format!(", "to_vec(",
    ];
    for file in files {
        if file.starts_with("src/big") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        // The unit tests at the end of src/lib.rs may use std; the library code does not.
        let end = lines
            .iter()
            .position(|l| l.trim() == "mod tests {")
            .unwrap_or(lines.len());
        for (i, line) in lines.iter().take(end).enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            if code == "extern crate alloc;" {
                assert!(file.ends_with("lib.rs"), "{}", file.display());
                assert_eq!(lines[i - 1].trim(), "#[cfg(feature = \"exact\")]");
            }
            for w in words {
                assert!(!code.contains(w), "{}:{}: {w}", file.display(), i + 1);
            }
        }
    }
}
