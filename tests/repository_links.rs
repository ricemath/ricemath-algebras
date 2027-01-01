//! Repository checks for local documentation links, audit records and oracle-generator regressions.
//! These need files and tools outside the crate package, so `Cargo.toml` excludes this target;
//! tools/gate.sh runs it in the repository.

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guides, when following local links, then targets stay in the repo and exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut documents = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            documents.push(path);
        }
    }
    for document in documents {
        let contents = std::fs::read_to_string(&document)?;
        for tail in contents.split("](").skip(1) {
            let (link, _) = tail.split_once(')').ok_or("unclosed link")?;
            if link.starts_with("https://") {
                continue; // an absolute link to the repository page, not a local file
            }
            let (target, _) = link.split_once('#').unwrap_or((link, ""));
            let parent = document.parent().ok_or("document parent")?;
            let resolved = if target.is_empty() {
                document.clone()
            } else {
                parent.join(target)
            };
            assert!(resolved.exists(), "{}: {link}", document.display());
            assert!(resolved.canonicalize()?.starts_with(&root), "{link}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod common;

#[path = "sverif/repository.rs"]
mod sverif_repository;
