//! The examples of docs/c-api.md are compiled, run and compared with the printed result of the page.
#![cfg(test)]
use std::path::{Path, PathBuf};
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");
const PRE: &str = "#include \"ricemath_algebras.h\"\n#include <stdio.h>\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The folder of the test profile, such as `target/debug`.
fn profile_dir() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    exe.ancestors()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n == "debug" || n == "release")
        })
        .expect("a debug or release folder above the test program")
        .to_path_buf()
}

fn static_library() -> PathBuf {
    let dir = profile_dir();
    let lib = dir.join("libricemath_algebras_capi.a");
    let mut cargo = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.args([
        "build",
        "--offline",
        "--locked",
        "-p",
        "ricemath-algebras-capi",
    ]);
    if dir.ends_with("release") {
        cargo.arg("--release");
    }
    let status = cargo.current_dir(root()).status().expect("cargo build");
    assert!(status.success(), "cargo build of the C library failed");
    assert!(lib.exists(), "missing {}", lib.display());
    lib
}

/// Pairs of (code block, printed result) that follow the given marker.
fn examples(marker: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for part in PAGE.split(marker).skip(1) {
        let code = part
            .strip_prefix("\n```c\n")
            .and_then(|p| p.split_once("\n```\n").or_else(|| p.split_once("```\n")))
            .expect("a c block after the marker");
        let rest = code.1;
        let text = rest
            .split_once("```text\n")
            .expect("a text block after the example");
        let printed = text.1.split_once("```").expect("end of the text block").0;
        found.push((code.0.to_string(), printed.to_string()));
    }
    found
}

fn compile_and_run(dir: &Path, name: &str, source: &str, lib: &Path) -> String {
    let c_file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    std::fs::write(&c_file, source).unwrap();
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c_file)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc");
    assert!(
        build.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe).output().expect("run");
    String::from_utf8(run.stdout).unwrap()
}

#[test]
fn page_examples_print_the_result_of_the_page() {
    // Given each example of docs/c-api.md, when it is compiled and run, then its output is the block after it.
    let dir = std::env::temp_dir().join(format!("c-api-page-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lib = static_library();
    let bodies = examples("<!-- example: body -->");
    assert!(
        bodies.len() >= 55,
        "one example for each function, found {}",
        bodies.len()
    );
    let mut source = String::from(PRE);
    source.extend(
        bodies
            .iter()
            .enumerate()
            .map(|(i, (code, _))| format!("static int ex_{i}(void) {{\n{code}\nreturn 0;\n}}\n")),
    );
    source += "int main(void) {\n";
    source.extend(
        (0..bodies.len())
            .map(|i| format!("(void)printf(\"@@ {i}\\n\"); if (ex_{i}() != 0) {{ return 1; }}\n")),
    );
    source += "return 0;\n}\n";
    let output = compile_and_run(&dir, "bodies", &source, &lib);
    let parts: Vec<&str> = output.split("@@ ").skip(1).collect();
    assert_eq!(parts.len(), bodies.len(), "an example stopped early");
    for (i, ((_, printed), part)) in bodies.iter().zip(parts).enumerate() {
        let got = part.split_once('\n').unwrap().1;
        assert_eq!(
            got.trim_end(),
            printed.trim_end(),
            "example {i} of the functions"
        );
    }
    let programs = examples("<!-- example: program -->");
    assert_eq!(programs.len(), 2, "the quick start has two programs");
    for (i, (code, printed)) in programs.iter().enumerate() {
        let got = compile_and_run(&dir, &format!("program{i}"), code, &lib);
        assert_eq!(
            got.trim_end(),
            printed.trim_end(),
            "quick start program {i}"
        );
    }
}

#[test]
fn page_has_a_section_for_each_exported_function() {
    // Given the header, when each exported name is searched in the page, then it has a section with the parts.
    let header = std::fs::read_to_string(root().join("capi/include/ricemath_algebras.h")).unwrap();
    let mut count = 0;
    for name in header.split("rm_algebras_").skip(1) {
        let name: String = name
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let is_function = header.contains(&format!("rm_algebras_{name}("));
        if !is_function || name.starts_with("error_kind") || name == "version" {
            continue;
        }
        count += 1;
        let heading = format!("`: `rm_algebras_{name}`\n");
        let at = PAGE
            .find(&heading)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let section = &PAGE[at..];
        let section = &section[..section.find("\n### ").unwrap_or(section.len())];
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(part), "{name} has no {part}");
        }
    }
    assert!(count >= 55, "found {count} functions");
}
