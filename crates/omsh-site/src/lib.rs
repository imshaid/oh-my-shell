//! Builds the documentation site in `docs/` (GitHub Pages serves `main`, `/docs`).
//!
//! The sources are in `site/` at the root of the repository: the pages (`site/pages`), the
//! terminal captures (`site/captures`), the cover, the style sheet, the scripts and the fonts. The
//! generator turns them into plain files; nothing runs on the server and nothing is built by
//! GitHub. `cargo run -p omsh-site` writes the files, `cargo run -p omsh-site -- --check` says
//! whether the files in `docs/` are the ones the sources make, and the test
//! `tests/up_to_date.rs` fails when they are not.
//!
//! The generator owns `docs/*.html`, `docs/assets/` and `docs/fonts/`. The Markdown files of
//! `docs/` and `.nojekyll` are not its; it never writes or removes them.
//!
//! This crate is for development only. It is not published, nothing depends on it, and no release
//! command builds it (`tests/not_shipped.rs` checks all of that).

pub mod check;
pub mod html;
pub mod layout;
pub mod page;
pub mod reference;
pub mod search;
pub mod term;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use page::{Facts, Page};

/// The site as files: served path (relative to `docs/`) to bytes.
#[derive(Debug, Default)]
pub struct Site {
    pub files: BTreeMap<String, Vec<u8>>,
}

/// The root of the repository.
#[must_use]
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The version, the repository address and the install command: the facts the pages quote.
#[must_use]
pub fn facts() -> Facts {
    let repo = env!("CARGO_PKG_REPOSITORY").to_owned();
    Facts {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        install: format!("curl -fsSL {repo}/releases/latest/download/install.sh | sh"),
        repo,
    }
}

/// A path `docs/` holds that the generator writes (and may remove).
#[must_use]
pub fn is_owned(served: &str) -> bool {
    served.starts_with("assets/")
        || served.starts_with("fonts/")
        || (!served.contains('/') && served.ends_with(".html"))
}

fn read_dir_files(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        if entry.path().is_file() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = fs::read(entry.path()).map_err(|error| format!("{name}: {error}"))?;
            out.push((name, bytes));
        }
    }
    out.sort();
    Ok(out)
}

fn text(bytes: Vec<u8>, name: &str) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|_| format!("{name} is not UTF-8"))
}

/// Builds the whole site in memory.
///
/// # Errors
/// Every problem found, one string each: a bad page source, a capture the format does not allow,
/// a capture no page shows, a link that goes nowhere.
pub fn build(root: &Path) -> Result<Site, Vec<String>> {
    let facts = facts();
    let src = root.join("site");
    let mut problems = Vec::new();
    let mut site = Site::default();

    let mut captures = BTreeMap::new();
    for (name, bytes) in read_dir_files(&src.join("captures")).map_err(|e| vec![e])? {
        let Some(stem) = name.strip_suffix(".ansi") else {
            problems.push(format!("site/captures/{name}: a capture ends in .ansi"));
            continue;
        };
        match text(bytes, &name).and_then(|body| term::parse(&body)) {
            Ok(capture) => {
                captures.insert(stem.to_owned(), capture);
            }
            Err(error) => problems.push(format!("site/captures/{name}: {error}")),
        }
    }

    let mut pages: Vec<Page> = Vec::new();
    for (name, bytes) in read_dir_files(&src.join("pages")).map_err(|e| vec![e])? {
        match text(bytes, &name).and_then(|body| page::load(&name, &body, &facts, &captures)) {
            Ok(page) => pages.push(page),
            Err(error) => problems.push(error),
        }
    }
    let mut seen = BTreeMap::new();
    for page in &pages {
        if let Some(other) = seen.insert(page.slug.clone(), page.order) {
            problems.push(format!(
                "two pages are called {} ({other} and {})",
                page.slug, page.order
            ));
        }
    }
    for name in captures.keys() {
        if !pages.iter().any(|page| page.captures.contains(name)) {
            problems.push(format!("site/captures/{name}.ansi is shown on no page"));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    let ordered = layout::in_order(&pages);
    let Some(first) = ordered.first() else {
        return Err(vec!["there are no pages in site/pages".to_owned()]);
    };
    for index in 0..ordered.len() {
        site.files.insert(
            format!("{}.html", ordered[index].slug),
            layout::doc_page(&facts, &ordered, index).into_bytes(),
        );
    }
    let cover = fs::read_to_string(src.join("cover.html"))
        .map_err(|e| vec![format!("site/cover.html: {e}")])
        .and_then(|body| {
            page::expand_terms("site/cover.html", &body, &captures).map_err(|e| vec![e])
        })?;
    site.files.insert(
        "index.html".to_owned(),
        layout::cover(&facts, &cover, &format!("{}.html", first.slug)).into_bytes(),
    );
    match search::index_js(&ordered) {
        Ok(js) => {
            site.files
                .insert("assets/search-index.js".to_owned(), js.into_bytes());
        }
        Err(error) => problems.push(error),
    }
    for (name, bytes) in read_dir_files(&src.join("assets")).map_err(|e| vec![e])? {
        site.files.insert(format!("assets/{name}"), bytes);
    }
    for (name, bytes) in read_dir_files(&src.join("fonts")).map_err(|e| vec![e])? {
        site.files.insert(format!("fonts/{name}"), bytes);
    }
    for (path, bytes) in &mut site.files {
        if path.ends_with(".html") {
            let text = String::from_utf8_lossy(bytes);
            *bytes = html::open_outside_links(&text).into_bytes();
        }
    }
    problems.extend(check::documents(&site.files, &facts.repo));
    if problems.is_empty() {
        Ok(site)
    } else {
        Err(problems)
    }
}

/// The differences between `site` and what `docs/` holds, one line each. Empty means up to date.
#[must_use]
pub fn stale(root: &Path, site: &Site) -> Vec<String> {
    let docs = root.join("docs");
    let mut out = Vec::new();
    for (served, bytes) in &site.files {
        match fs::read(docs.join(served)) {
            Ok(have) if &have == bytes => {}
            Ok(_) => out.push(format!("docs/{served} differs from what the sources make")),
            Err(_) => out.push(format!("docs/{served} is missing")),
        }
    }
    for served in owned_on_disk(&docs) {
        if !site.files.contains_key(&served) {
            out.push(format!("docs/{served} is not made by the sources"));
        }
    }
    out
}

/// The files of `docs/` the generator owns, as served paths.
#[must_use]
pub fn owned_on_disk(docs: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![docs.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(relative) = path.strip_prefix(docs) {
                let served = relative.to_string_lossy().replace('\\', "/");
                if is_owned(&served) {
                    out.push(served);
                }
            }
        }
    }
    out.sort();
    out
}

/// Writes the site into `docs/` and removes the owned files it no longer makes.
///
/// # Errors
/// A file that cannot be written or removed.
pub fn write(root: &Path, site: &Site) -> io::Result<()> {
    let docs = root.join("docs");
    for served in owned_on_disk(&docs) {
        if !site.files.contains_key(&served) {
            fs::remove_file(docs.join(&served))?;
        }
    }
    for (served, bytes) in &site.files {
        let path = docs.join(served);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        if fs::read(&path).ok().as_deref() != Some(bytes.as_slice()) {
            fs::write(&path, bytes)?;
        }
    }
    // A folder left empty by the removals above is not kept.
    for folder in ["assets", "fonts"] {
        let path = docs.join(folder);
        if path.is_dir() && fs::read_dir(&path)?.next().is_none() {
            fs::remove_dir(&path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_generator_owns() {
        assert!(is_owned("index.html"));
        assert!(is_owned("quick-start.html"));
        assert!(is_owned("assets/site.css"));
        assert!(is_owned("fonts/x.woff2"));
        assert!(!is_owned("user-guide.md"));
        assert!(!is_owned(".nojekyll"));
        assert!(!is_owned("other/page.html"));
    }

    #[test]
    fn the_install_command_comes_from_the_repository_address() {
        let facts = facts();
        assert_eq!(
            facts.install,
            "curl -fsSL https://github.com/imshaid/oh-my-shell/releases/latest/download/install.sh | sh"
        );
    }
}
