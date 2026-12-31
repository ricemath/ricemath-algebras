//! Reads the workflow files: each `$LIB_` name is defined, each job that calls `cpanm` or `pytest`
//! installs it, and each job with `javac`, `java` or `mvn` has the setup-java step.
//! The crate file has no .github folder: then the test prints a message and passes.

use std::fs;
use std::path::Path;

/// One job: its name and its text.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn code_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect()
}

fn calls(text: &str, word: &str) -> bool {
    code_lines(text).iter().any(|l| {
        let l = l.trim_start_matches([' ', '-']);
        let l = l.strip_prefix("run:").unwrap_or(l).trim_start();
        l.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '.'))
            .any(|w| w == word)
            && !l.starts_with("name:")
    })
}

/// `$LIB_X` names used but not defined (checks one workflow text).
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut missing = Vec::new();
    let b: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == 'L' && text[text.char_indices().nth(i).unwrap().0..].starts_with("LIB_") {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_uppercase() || b[j] == '_' || b[j].is_ascii_digit())
            {
                j += 1;
            }
            let name: String = b[i..j].iter().collect();
            let defined = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{name}:")));
            if !defined && !missing.contains(&name) {
                missing.push(name);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    missing
}

fn problems(file: &str, text: &str) -> Vec<String> {
    let mut p = Vec::new();
    for n in undefined_lib_names(text) {
        p.push(format!("{file}: {n} is used and not defined"));
    }
    for (job, body) in jobs(text) {
        let setup_java = body.contains("actions/setup-java@");
        for w in ["javac", "java", "mvn"] {
            if calls(&body, w) && !setup_java {
                p.push(format!("{file}: job {job} calls {w} without setup-java"));
            }
        }
        if calls(&body, "cpanm")
            && !(body.contains("install -y cpanminus")
                && body.contains("PERL5LIB")
                && body.contains("GITHUB_ENV"))
        {
            p.push(format!(
                "{file}: job {job} calls cpanm without install and PERL5LIB in GITHUB_ENV"
            ));
        }
        if (calls(&body, "pytest") || body.contains("-m pytest")) && !body.contains("install") {
            p.push(format!(
                "{file}: job {job} calls pytest without an install step"
            ));
        }
        if body.contains("JAVA_HOME_") {
            p.push(format!("{file}: job {job} searches machine Java names"));
        }
    }
    p
}

#[test]
fn workflows_define_and_install_what_they_call() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here (crate file): skipped");
        return;
    }
    let mut all = Vec::new();
    for e in fs::read_dir(&dir).expect("read workflows") {
        let path = e.unwrap().path();
        if path.extension().is_some_and(|x| x == "yml") {
            let text = fs::read_to_string(&path).expect("read workflow");
            all.extend(problems(
                &path.file_name().unwrap().to_string_lossy(),
                &text,
            ));
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn undefined_lib_name_is_reported_with_its_name() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_MISSING".to_string()]);
    assert!(problems("t.yml", text)[0].contains("LIB_MISSING"));
}

#[test]
fn java_job_without_setup_java_is_reported() {
    let text = "jobs:\n  j:\n    steps:\n      - run: javac X.java\n";
    assert!(problems("t.yml", text)[0].contains("setup-java"));
}
