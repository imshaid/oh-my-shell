//! Checks on the finished site: every link and anchor goes somewhere, nothing is loaded from
//! another host, and every file a page needs exists.

use std::collections::{BTreeMap, BTreeSet};

use crate::html::{self, Node};

/// Hosts a visible link (`<a href>`) may point to besides the repository. Nothing is ever
/// loaded from them: scripts, styles, fonts and images come from this site only.
///
/// - `ollama.com`: the page to download Ollama, linked from the setup page.
/// - `platform.claude.com`: Anthropic's page for API keys and the instructions for them.
/// - `platform.openai.com`: OpenAI's quickstart, which says where to create a key.
/// - `aistudio.google.com`: Google's page for Gemini API keys.
pub const LINKED_HOSTS: [&str; 4] = [
    "ollama.com",
    "platform.claude.com",
    "platform.openai.com",
    "aistudio.google.com",
];

/// The ids of a document.
fn ids(nodes: &[Node]) -> BTreeSet<String> {
    nodes
        .iter()
        .filter_map(|node| html::attr(node, "id"))
        .map(str::to_owned)
        .collect()
}

/// Looks at every `.html` file of `files` (served path to bytes) and returns the problems.
#[must_use]
pub fn documents(files: &BTreeMap<String, Vec<u8>>, repo: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut parsed: BTreeMap<&str, Vec<Node>> = BTreeMap::new();
    for (path, bytes) in files.iter().filter(|(path, _)| path.ends_with(".html")) {
        let text = String::from_utf8_lossy(bytes);
        match html::parse(&text).and_then(|nodes| html::check_balanced(&nodes).map(|()| nodes)) {
            Ok(nodes) => {
                parsed.insert(path, nodes);
            }
            Err(error) => problems.push(format!("{path}: {error}")),
        }
    }
    let all_ids: BTreeMap<&str, BTreeSet<String>> = parsed
        .iter()
        .map(|(path, nodes)| (*path, ids(nodes)))
        .collect();
    for (path, nodes) in &parsed {
        for node in nodes {
            let Node::Open(name, _) = node else { continue };
            // What the browser loads: only files of this site.
            for key in ["src", "href"] {
                let Some(value) = html::attr(node, key) else {
                    continue;
                };
                if name == "a" {
                    link(path, value, repo, files, &all_ids, &mut problems);
                    if key == "href" {
                        new_tab(path, node, value, &mut problems);
                    }
                } else if value.contains("://")
                    || value.starts_with("//")
                    || value.starts_with("data:")
                {
                    problems.push(format!(
                        "{path}: <{name} {key}={value:?}> loads from outside the site"
                    ));
                } else if !files.contains_key(value) {
                    problems.push(format!(
                        "{path}: <{name} {key}={value:?}> is not a file of the site"
                    ));
                }
            }
        }
    }
    problems
}

/// A link to another site opens in a new tab and says `noopener noreferrer`; a link inside the
/// site never has a `target`.
fn new_tab(path: &str, node: &Node, value: &str, problems: &mut Vec<String>) {
    let target = html::attr(node, "target");
    if value.starts_with("https://") {
        let rel = html::attr(node, "rel").unwrap_or("");
        if target != Some("_blank") || rel != "noopener noreferrer" {
            problems.push(format!(
                "{path}: {value} must open in a new tab with target=\"_blank\" rel=\"noopener noreferrer\""
            ));
        }
    } else if target.is_some() {
        problems.push(format!(
            "{path}: {value} is inside the site and has a target"
        ));
    }
}

fn link(
    path: &str,
    value: &str,
    repo: &str,
    files: &BTreeMap<String, Vec<u8>>,
    ids: &BTreeMap<&str, BTreeSet<String>>,
    problems: &mut Vec<String>,
) {
    if value.starts_with("http://") {
        problems.push(format!("{path}: {value} is not https"));
    } else if value.starts_with("https://") {
        let ok = value == repo
            || value.starts_with(&format!("{repo}/"))
            || LINKED_HOSTS.iter().any(|host| {
                value.starts_with(&format!("https://{host}/")) || value == format!("https://{host}")
            });
        if !ok {
            problems.push(format!(
                "{path}: {value} is neither the repository nor a listed host"
            ));
        }
    } else if value.contains(':') || value.starts_with("//") {
        problems.push(format!("{path}: {value} is not a link the site may have"));
    } else {
        let (file, fragment) = match value.split_once('#') {
            Some((file, fragment)) => (file, Some(fragment)),
            None => (value, None),
        };
        let target = if file.is_empty() { path } else { file };
        if !files.contains_key(target) {
            problems.push(format!(
                "{path}: {value} goes to {target}, which is not a file of the site"
            ));
        } else if let Some(fragment) = fragment {
            match ids.get(target) {
                Some(set) if set.contains(fragment) => {}
                _ => problems.push(format!(
                    "{path}: {value}: {target} has no element with id {fragment:?}"
                )),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(pages: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
        let mut files: BTreeMap<String, Vec<u8>> = pages
            .iter()
            .map(|(p, h)| ((*p).to_owned(), h.as_bytes().to_vec()))
            .collect();
        files.insert("assets/site.css".to_owned(), b"a{}".to_vec());
        files
    }

    const REPO: &str = "https://example.invalid/r";

    #[test]
    fn good_links_pass() {
        let files = site(&[
            (
                "a.html",
                "<h2 id=\"x\">X</h2><a href=\"b.html#y\">b</a><a href=\"#x\">x</a><a href=\"https://example.invalid/r/blob/main/LICENSE\" target=\"_blank\" rel=\"noopener noreferrer\">l</a><link href=\"assets/site.css\">",
            ),
            ("b.html", "<h2 id=\"y\">Y</h2>"),
        ]);
        assert_eq!(documents(&files, REPO), Vec::<String>::new());
    }

    #[test]
    fn an_outside_link_without_a_new_tab_and_an_inside_link_with_one_are_named() {
        let files = site(&[
            (
                "a.html",
                "<a href=\"https://example.invalid/r\">r</a><a href=\"https://example.invalid/r/x\" target=\"_blank\">t</a><a href=\"b.html\" target=\"_blank\">b</a>",
            ),
            ("b.html", "<p>b</p>"),
        ]);
        let problems = documents(&files, REPO);
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems[0].contains("must open in a new tab"));
        assert!(problems[2].contains("is inside the site and has a target"));
    }

    #[test]
    fn bad_links_are_named() {
        let files = site(&[
            (
                "a.html",
                "<a href=\"missing.html\">m</a><a href=\"b.html#nope\">n</a><a href=\"#none\">z</a><a href=\"https://other.invalid/\" target=\"_blank\" rel=\"noopener noreferrer\">o</a><a href=\"http://example.invalid/r\">h</a><a href=\"mailto:x@y\">m</a>",
            ),
            (
                "b.html",
                "<p>b</p><script src=\"https://cdn.invalid/x.js\"></script><img src=\"nothing.png\">",
            ),
        ]);
        let problems = documents(&files, REPO).join("\n");
        for needle in [
            "missing.html",
            "has no element with id \"nope\"",
            "has no element with id \"none\"",
            "other.invalid",
            "not https",
            "mailto:x@y",
            "loads from outside",
            "nothing.png",
        ] {
            assert!(
                problems.contains(needle),
                "{needle} not reported in:\n{problems}"
            );
        }
    }
}
