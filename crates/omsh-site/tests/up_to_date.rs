//! `docs/` is exactly what the sources in `site/` make, and holds nothing else of its own.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "helpers of a test file may panic on a broken setup, as the tests themselves do"
)]

use std::fs;
use std::path::{Path, PathBuf};

use omsh_site::{Site, build, is_owned, repo_root, stale, write};

fn all_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(folder) = stack.pop() {
        for entry in fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

#[test]
fn docs_is_what_the_sources_make() {
    let root = repo_root();
    let site = build(&root).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
    let stale = stale(&root, &site);
    assert!(
        stale.is_empty(),
        "run `cargo run -p omsh-site` and commit docs/:\n{}",
        stale.join("\n")
    );
}

#[test]
fn docs_holds_only_the_site_the_markdown_and_nojekyll() {
    let docs = repo_root().join("docs");
    let mut odd = Vec::new();
    for path in all_files(&docs) {
        let served = path
            .strip_prefix(&docs)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let markdown = !served.contains('/') && served.ends_with(".md");
        if !(is_owned(&served) || markdown || served == ".nojekyll") {
            odd.push(served);
        }
    }
    assert!(odd.is_empty(), "files in docs/ that nothing owns: {odd:?}");
}

/// A folder of our own in the scratch area (never inside the repository).
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("omsh-site-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("docs")).unwrap();
    dir
}

#[test]
fn stale_sees_a_changed_a_missing_and_an_extra_file_and_write_repairs_them() {
    let root = scratch("stale");
    let mut site = Site::default();
    site.files
        .insert("index.html".to_owned(), b"<p>a</p>".to_vec());
    site.files
        .insert("assets/site.css".to_owned(), b"a{}".to_vec());
    assert_eq!(stale(&root, &site).len(), 2, "both files are missing");
    write(&root, &site).unwrap();
    assert!(stale(&root, &site).is_empty());

    fs::write(root.join("docs/index.html"), b"changed").unwrap();
    fs::write(root.join("docs/old.html"), b"left behind").unwrap();
    fs::write(root.join("docs/notes.md"), b"not ours").unwrap();
    let report = stale(&root, &site).join("\n");
    assert!(report.contains("docs/index.html differs"), "{report}");
    assert!(report.contains("docs/old.html is not made"), "{report}");
    assert!(!report.contains("notes.md"), "{report}");

    write(&root, &site).unwrap();
    assert!(stale(&root, &site).is_empty());
    assert!(
        !root.join("docs/old.html").exists(),
        "an owned file the site no longer makes is removed"
    );
    assert!(
        root.join("docs/notes.md").exists(),
        "a Markdown file is never touched"
    );
    let _ = fs::remove_dir_all(&root);
}
