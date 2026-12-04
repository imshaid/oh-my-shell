//! What the finished site promises, checked on the files in `docs/`: it loads nothing from another
//! host, its scripts do what they say and nothing more, every font is used and licensed, both
//! themes are readable, the install command and the version are true, and no private or personal
//! text is in it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "helpers of a test file may panic on a broken setup, as the tests themselves do"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use omsh_site::html::{self, Node};
use omsh_site::{check, facts, repo_root};

fn docs() -> PathBuf {
    repo_root().join("docs")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

/// The served names of the generated pages: `docs/*.html`.
fn page_names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(docs())
        .unwrap()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".html"))
        .collect();
    names.sort();
    names
}

fn nodes_of(name: &str) -> Vec<Node> {
    html::parse(&read(&docs().join(name))).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn files_in(sub: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(docs().join(sub))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    out.sort();
    out
}

#[test]
fn there_is_a_cover_and_at_least_one_page() {
    let names = page_names();
    assert!(names.contains(&"index.html".to_owned()));
    assert!(names.len() >= 2, "{names:?}");
}

// -- markup ---------------------------------------------------------------------------------

const ELEMENTS: [&str; 41] = [
    "html",
    "head",
    "meta",
    "title",
    "link",
    "script",
    "body",
    "a",
    "button",
    "div",
    "span",
    "p",
    "h1",
    "h2",
    "h3",
    "ul",
    "ol",
    "li",
    "nav",
    "main",
    "article",
    "aside",
    "header",
    "footer",
    "pre",
    "code",
    "kbd",
    "strong",
    "em",
    "figure",
    "figcaption",
    "table",
    "thead",
    "tbody",
    "tr",
    "th",
    "td",
    "svg",
    "path",
    "rect",
    "br",
];

const ATTRIBUTES: [&str; 32] = [
    "target",
    "lang",
    "charset",
    "name",
    "content",
    "rel",
    "href",
    "src",
    "as",
    "type",
    "crossorigin",
    "class",
    "id",
    "hidden",
    "aria-label",
    "aria-controls",
    "aria-expanded",
    "aria-current",
    "tabindex",
    "data-cols",
    "data-rows",
    "data-cmds",
    "width",
    "height",
    "viewbox",
    "fill",
    "stroke",
    "d",
    "xmlns",
    "defer",
    "x",
    "y",
];

#[test]
fn every_page_uses_only_known_elements_and_attributes() {
    let mut problems = Vec::new();
    for name in page_names() {
        let nodes = nodes_of(&name);
        html::check_balanced(&nodes).unwrap_or_else(|error| panic!("{name}: {error}"));
        for node in &nodes {
            let Node::Open(element, attrs) = node else {
                continue;
            };
            if !ELEMENTS.contains(&element.as_str()) {
                problems.push(format!(
                    "{name}: <{element}> is not an element the site uses"
                ));
            }
            for (key, _) in attrs {
                let known = ATTRIBUTES.contains(&key.as_str())
                    || matches!(
                        key.as_str(),
                        "stroke-width" | "rx" | "aria-hidden" | "aria-live"
                    );
                if !known {
                    problems.push(format!(
                        "{name}: <{element} {key}> is not an attribute the site uses"
                    ));
                }
                if key.starts_with("on") || key == "style" {
                    problems.push(format!(
                        "{name}: <{element} {key}> (inline script or style)"
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_page_has_its_basics() {
    for name in page_names() {
        let nodes = nodes_of(&name);
        let count = |tag: &str| nodes.iter().filter(|n| html::is_open(n, tag)).count();
        assert_eq!(count("title"), 1, "{name}: one <title>");
        assert_eq!(count("main"), 1, "{name}: one <main>");
        assert!(
            nodes.iter().any(|n| html::attr(n, "id") == Some("main")),
            "{name}: main has id=main"
        );
        let lang = nodes
            .iter()
            .find(|n| html::is_open(n, "html"))
            .and_then(|n| html::attr(n, "lang"));
        assert_eq!(lang, Some("en"), "{name}: lang");
        if name != "index.html" {
            assert_eq!(count("h1"), 1, "{name}: one <h1>");
        }
        // The theme script is the first script and is not deferred (it must run before paint).
        let scripts: Vec<&Node> = nodes
            .iter()
            .filter(|n| html::is_open(n, "script"))
            .collect();
        assert_eq!(
            html::attr(scripts[0], "src"),
            Some("assets/theme.js"),
            "{name}"
        );
        assert!(
            html::attr(scripts[0], "defer").is_none(),
            "{name}: theme.js must block"
        );
        // Every h2 and h3 has an id the "on this page" list can point to.
        for node in &nodes {
            if name != "index.html" && (html::is_open(node, "h2") || html::is_open(node, "h3")) {
                assert!(
                    html::attr(node, "id").is_some(),
                    "{name}: a heading without an id"
                );
            }
        }
    }
}

#[test]
fn links_and_anchors_all_go_somewhere() {
    // The same check the build runs, on the files as they are on disk.
    let mut files = std::collections::BTreeMap::new();
    for name in page_names() {
        files.insert(name.clone(), fs::read(docs().join(&name)).unwrap());
    }
    for sub in ["assets", "fonts"] {
        for path in files_in(sub) {
            let served = format!("{sub}/{}", path.file_name().unwrap().to_string_lossy());
            files.insert(served, fs::read(&path).unwrap());
        }
    }
    let problems = check::documents(&files, &facts().repo);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn repository_links_point_to_files_that_exist() {
    let repo = facts().repo;
    let mut missing = Vec::new();
    for name in page_names() {
        for node in nodes_of(&name) {
            let Some(href) = html::attr(&node, "href") else {
                continue;
            };
            let Some(rest) = href.strip_prefix(&format!("{repo}/blob/main/")) else {
                continue;
            };
            let path = rest.split('#').next().unwrap_or(rest);
            if !repo_root().join(path).exists() {
                missing.push(format!("{name}: {href}"));
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

// -- nothing from another host --------------------------------------------------------------

#[test]
fn the_site_loads_nothing_from_another_host() {
    let repo = facts().repo;
    let mut problems = Vec::new();
    // Style sheet and scripts: no address at all.
    for sub in ["assets"] {
        for path in files_in(sub) {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name.ends_with(".svg") {
                // The XML namespace of an SVG is a name, not an address that is fetched.
                let text = read(&path);
                assert!(
                    !text.contains("<script") && !text.contains("href"),
                    "{name}"
                );
                continue;
            }
            let text = read(&path);
            for needle in ["http://", "https://", "url(//", "@import"] {
                if text.contains(needle) && name != "search-index.js" {
                    problems.push(format!("assets/{name} contains {needle}"));
                }
            }
        }
    }
    // Pages: an address in an attribute may be a link to the repository, and nothing else.
    for name in page_names() {
        let text = read(&docs().join(&name));
        let mut rest = text.as_str();
        while let Some(at) = rest.find("://") {
            let start = rest[..at]
                .rfind(|c: char| !c.is_ascii_alphabetic())
                .map_or(0, |i| i + 1);
            let scheme = &rest[start..at];
            // Only an address that starts an attribute value can be loaded or followed
            // (`href="..."`, `src="..."`). One shown as text, in a terminal capture or a code
            // block, is just words.
            let is_attribute = start > 0 && rest.as_bytes()[start - 1] == b'"';
            if !is_attribute {
                rest = &rest[at + 3..];
                continue;
            }
            let tail: String = rest[at + 3..]
                .chars()
                .take_while(|c| !matches!(c, '"' | '<' | ' ' | '\''))
                .collect();
            let url = format!("{scheme}://{tail}");
            let hosts = check::LINKED_HOSTS
                .iter()
                .any(|host| url.starts_with(&format!("https://{host}")));
            if scheme != "https" || !(url == repo || url.starts_with(&format!("{repo}/")) || hosts)
            {
                problems.push(format!("{name}: {url}"));
            }
            rest = &rest[at + 3..];
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn scripts_come_from_assets_and_pages_hold_no_code() {
    for name in page_names() {
        let nodes = nodes_of(&name);
        for (i, node) in nodes.iter().enumerate() {
            if html::is_open(node, "script") {
                let src =
                    html::attr(node, "src").unwrap_or_else(|| panic!("{name}: an inline script"));
                assert!(
                    src.starts_with("assets/") && src.ends_with(".js") && !src.contains(".."),
                    "{name}: {src}"
                );
                assert!(
                    !matches!(nodes.get(i + 1), Some(Node::Raw(code)) if !code.trim().is_empty()),
                    "{name}: script with code"
                );
            }
            assert!(!html::is_open(node, "style"), "{name}: an inline <style>");
            if html::is_open(node, "link") && html::attr(node, "rel") == Some("stylesheet") {
                assert_eq!(html::attr(node, "href"), Some("assets/site.css"), "{name}");
            }
        }
    }
}

// -- the scripts ----------------------------------------------------------------------------

/// What the scripts may not do, as text. (Strict on purpose: a match is a reason to look.)
const BANNED_IN_JS: [&str; 17] = [
    "fetch(",
    "XMLHttpRequest",
    "WebSocket",
    "sendBeacon",
    "import(",
    "eval(",
    "new Function",
    "document.cookie",
    "sessionStorage",
    "indexedDB",
    "EventSource",
    "document.write",
    "postMessage",
    "navigator.geolocation",
    "serviceWorker",
    "window.name",
    "importScripts",
];

/// The code without `/* */` blocks and `//` comments (no string of ours holds `//`).
fn without_comments(code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        rest = &rest[rest.find("*/").map_or(rest.len(), |end| end + 2)..];
    }
    out.push_str(rest);
    out.lines()
        .map(|line| line.find("//").map_or(line, |at| &line[..at]))
        .collect::<Vec<_>>()
        .join("\n")
}

fn scripts() -> Vec<(String, String)> {
    ["site.js", "theme.js"]
        .iter()
        .map(|name| ((*name).to_owned(), read(&docs().join("assets").join(name))))
        .collect()
}

#[test]
fn the_scripts_make_no_requests_and_store_only_three_preferences() {
    let mut problems = Vec::new();
    for (name, code) in scripts() {
        let code = without_comments(&code);
        for needle in BANNED_IN_JS {
            if code.contains(needle) {
                problems.push(format!("{name} contains {needle}"));
            }
        }
        // Every call on localStorage is a read, a write or a removal.
        for (at, _) in code.match_indices("localStorage") {
            let after = &code[at + "localStorage".len()..];
            if !(after.starts_with(".getItem(")
                || after.starts_with(".setItem(")
                || after.starts_with(".removeItem("))
            {
                problems.push(format!(
                    "{name}: localStorage used in a way the site does not allow"
                ));
            }
        }
        // The only keys.
        for (at, _) in code.match_indices("'omsh-") {
            let key: String = code[at + 1..].chars().take_while(|c| *c != '\'').collect();
            if !["omsh-theme", "omsh-motion", "omsh-speed"].contains(&key.as_str()) {
                problems.push(format!("{name}: the key {key:?}"));
            }
        }
        // `innerHTML` is only ever emptied, never given text from anywhere.
        for (at, _) in code.match_indices(".innerHTML") {
            if !code[at + ".innerHTML".len()..]
                .trim_start()
                .starts_with("= ''")
            {
                problems.push(format!(
                    "{name}: innerHTML is set to something other than ''"
                ));
            }
        }
    }
    let site_js = without_comments(&scripts().remove(0).1);
    for key in ["omsh-theme", "omsh-motion", "omsh-speed"] {
        assert!(site_js.contains(key), "site.js does not use {key}");
    }
    // The one script the code adds at run time is the search index of this site.
    assert_eq!(site_js.matches("script.src =").count(), 1);
    assert!(site_js.contains("script.src = 'assets/search-index.js'"));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The docs pages keep the full privacy note (with its `#privacy` anchor). The cover says the
/// promise in one line and links to that note, so it never repeats the technical detail.
#[test]
fn the_promise_is_on_every_page() {
    for name in page_names() {
        let nodes = nodes_of(&name);
        let text = html::text_of(&nodes);
        let line = "No tracking, no cookies, nothing loaded from another host.";
        assert!(text.contains(line), "{name} does not say: {line}");
        if name == "index.html" {
            let raw = read(&docs().join(&name));
            assert!(
                raw.contains("quick-start.html#privacy\">Privacy</a>"),
                "the cover does not link to the full privacy note"
            );
            continue;
        }
        for needle in [
            "omsh-theme",
            "omsh-motion",
            "omsh-speed",
            "Without JavaScript every page and every terminal is shown in full.",
        ] {
            assert!(text.contains(needle), "{name} does not say: {needle}");
        }
        assert!(
            read(&docs().join(&name)).contains("<p class=\"promise\" id=\"privacy\">"),
            "{name} has no #privacy note"
        );
    }
}

// -- fonts ----------------------------------------------------------------------------------

#[test]
fn every_font_is_used_exists_and_is_licensed() {
    let css = read(&docs().join("assets/site.css"));
    let mut used = BTreeSet::new();
    let mut rest = css.as_str();
    while let Some(at) = rest.find("url(") {
        let tail = &rest[at + 4..];
        let end = tail.find(')').unwrap();
        let url = tail[..end].trim_matches(|c| c == '\'' || c == '"');
        assert!(
            url.starts_with("../fonts/"),
            "a url in the style sheet that is not a font of this site: {url}"
        );
        used.insert(url.trim_start_matches("../fonts/").to_owned());
        rest = &tail[end..];
    }
    let on_disk: BTreeSet<String> = files_in("fonts")
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".woff2"))
        .collect();
    assert_eq!(
        used, on_disk,
        "fonts used by the style sheet and fonts in docs/fonts differ"
    );
    for name in &on_disk {
        let bytes = fs::read(docs().join("fonts").join(name)).unwrap();
        assert_eq!(&bytes[..4], b"wOF2", "{name} is not a WOFF2 file");
    }
    for (family, license) in [
        ("Omsh Serif", "LICENSE-Omsh-Serif.txt"),
        ("JetBrains Mono", "LICENSE-JetBrains-Mono.txt"),
    ] {
        assert!(
            css.contains(&format!("font-family:'{family}'")),
            "{family} is not declared"
        );
        let text = read(&docs().join("fonts").join(license));
        assert!(
            text.contains("SIL OPEN FONT LICENSE"),
            "{license} is not the OFL"
        );
    }
    assert!(!css.contains("IBM Plex"), "the old typeface is still named");
    // Adobe reserves the name "Source" for Source Serif 4. A subset is a Modified Version (OFL FAQ
    // 2.6), so no font file, family name or style rule of ours may use it.
    assert!(
        !css.contains("Source Serif") && !css.contains("source-serif"),
        "the style sheet names the reserved font name"
    );
    for name in &on_disk {
        assert!(
            !name.to_lowercase().contains("source"),
            "{name}: a font file may not carry the reserved name"
        );
    }
    let readme = read(&docs().join("fonts/README.txt"));
    for needle in [
        "4.005R",
        "2.304",
        "sha256",
        "subset",
        "Reserved Font Name",
        "Omsh Serif",
    ] {
        assert!(
            readme.contains(needle),
            "fonts/README.txt does not say {needle}"
        );
    }
}

// -- both themes are readable ---------------------------------------------------------------

fn hex(value: &str) -> [f64; 3] {
    let v = value.trim_start_matches('#');
    let channel = |i: usize| f64::from(u8::from_str_radix(&v[i..i + 2], 16).unwrap()) / 255.0;
    [channel(0), channel(2), channel(4)]
}

fn luminance(value: &str) -> f64 {
    let lin = |c: f64| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b] = hex(value);
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The `--name:#hex` pairs between `start` and the next `}`.
fn variables(css: &str, start: &str) -> std::collections::BTreeMap<String, String> {
    let at = css
        .find(start)
        .unwrap_or_else(|| panic!("no block {start}"));
    let block = &css[at + start.len()..];
    let block = &block[..block.find('}').unwrap()];
    let mut out = std::collections::BTreeMap::new();
    for part in block.split(';') {
        if let Some((name, value)) = part.trim().split_once(':')
            && name.starts_with("--")
            && value.trim().starts_with('#')
            && value.trim().len() == 7
        {
            out.insert(name.trim().to_owned(), value.trim().to_owned());
        }
    }
    out
}

#[test]
fn text_is_readable_in_the_light_theme_and_in_both_dark_blocks() {
    let css = read(&docs().join("assets/site.css"));
    let light = variables(&css, ":root{");
    let dark = {
        let mut merged = light.clone();
        merged.extend(variables(&css, ":root[data-theme=dark]{"));
        merged
    };
    let system_dark = {
        let mut merged = light.clone();
        merged.extend(variables(&css, ":root:not([data-theme]){"));
        merged
    };
    assert_eq!(
        variables(&css, ":root[data-theme=dark]{"),
        variables(&css, ":root:not([data-theme]){"),
        "the two dark blocks must hold the same colors"
    );
    for (theme, v) in [
        ("light", &light),
        ("dark", &dark),
        ("system dark", &system_dark),
    ] {
        let pairs = [
            ("text", "--text", "--bg", 7.0),
            ("text on a surface", "--text", "--surface", 7.0),
            ("muted", "--muted", "--bg", 4.5),
            ("muted on a surface", "--muted", "--surface", 4.5),
            ("muted on code", "--muted", "--code-bg", 4.5),
            ("link", "--accent", "--bg", 4.5),
            ("link on a surface", "--accent", "--surface", 4.5),
            ("link on code", "--accent", "--code-bg", 4.5),
            ("strong link", "--accent-strong", "--bg", 4.5),
            ("button text", "--accent-ink", "--accent", 4.5),
            ("danger", "--danger", "--bg", 4.5),
            ("ok", "--ok", "--surface", 4.5),
            ("text on a marked word", "--text", "--mark", 4.5),
        ];
        for (what, fg, bg, least) in pairs {
            let ratio = contrast(&v[fg], &v[bg]);
            assert!(
                ratio >= least,
                "{theme}: {what} is {ratio:.2}:1 ({} on {}), needs {least}",
                v[fg],
                v[bg]
            );
        }
    }
    // The terminal keeps one dark palette in both themes: every color but the dark gray (which is
    // for backgrounds) must be readable on it.
    for (name, value) in &light {
        let palette = name
            .strip_prefix("--a")
            .is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()));
        if palette && name != "--a0" {
            let ratio = contrast(value, &light["--tbg"]);
            assert!(
                ratio >= 4.5,
                "terminal color {name} is {ratio:.2}:1 on the terminal background"
            );
        }
    }
    assert!(contrast(&light["--tfg"], &light["--tbg"]) >= 7.0);
    assert!(contrast(&light["--tmuted"], &light["--tbar"]) >= 4.5);
    // The check itself: a known pair.
    assert!((contrast("#000000", "#ffffff") - 21.0).abs() < 0.01);
}

// -- true facts -----------------------------------------------------------------------------

#[test]
fn the_install_command_is_the_readmes() {
    let readme = read(&repo_root().join("README.md"));
    let block: String = readme
        .lines()
        .find(|line| line.starts_with("curl ") && line.contains("install.sh"))
        .unwrap()
        .to_owned();
    assert_eq!(block.trim(), facts().install);
    let cover = html::text_of(&nodes_of("index.html"));
    assert!(cover.contains(&facts().install));
    let quick = html::text_of(&nodes_of("quick-start.html"));
    assert!(quick.contains(&facts().install));
}

#[test]
fn the_version_is_the_workspaces() {
    let manifest = read(&repo_root().join("Cargo.toml"));
    let line = manifest
        .lines()
        .find(|l| l.starts_with("version = "))
        .unwrap();
    assert_eq!(line, format!("version = \"{}\"", facts().version));
    for name in ["index.html", "quick-start.html"] {
        assert!(
            html::text_of(&nodes_of(name)).contains(&facts().version),
            "{name}"
        );
    }
    let cover = read(&docs().join("index.html"));
    assert!(cover.contains(&format!(
        "{}/releases/tag/v{}",
        facts().repo,
        facts().version
    )));
}

// -- no private or personal text ------------------------------------------------------------

/// `text` holds something shaped like an e-mail address.
fn has_email_shape(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    chars
        .windows(3)
        .any(|w| w[1] == '@' && w[0].is_alphanumeric() && w[2].is_alphanumeric())
}

/// `text` holds digits grouped like an identity number (3, 2, then 3 or more); a date is not one.
fn has_id_shape(text: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_digit() || c == '-'))
        .any(|chunk| {
            let parts: Vec<&str> = chunk.split('-').collect();
            parts
                .windows(3)
                .any(|w| w[0].len() == 3 && w[1].len() == 2 && w[2].len() >= 3)
        })
}

const PRIVATE_WORDS: [&str; 6] = [
    ".private",
    "CLAUDE.local",
    "BLUEPRINT",
    "PROGRESS",
    "surjo",
    "report material",
];

const SCHOOL_WORDS: [&str; 12] = [
    "course",
    "instructor",
    "team",
    "teammates",
    "member",
    "members",
    "viva",
    "classmate",
    "classmates",
    "student",
    "students",
    "university",
];

fn school_words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase().replace("of course", " ");
    let words: BTreeSet<&str> = lower.split(|c: char| !c.is_alphanumeric()).collect();
    let mut found: Vec<String> = SCHOOL_WORDS
        .iter()
        .filter(|w| words.contains(*w))
        .map(|w| (*w).to_owned())
        .collect();
    if text
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "CSE")
    {
        found.push("CSE".to_owned());
    }
    found
}

/// Everything the visitor can see or download except the fonts: pages, assets, captures, sources.
fn public_texts() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    for name in page_names() {
        out.push((format!("docs/{name}"), read(&docs().join(&name))));
    }
    for path in files_in("assets") {
        out.push((
            format!(
                "docs/assets/{}",
                path.file_name().unwrap().to_string_lossy()
            ),
            read(&path),
        ));
    }
    for sub in ["site/captures", "site/pages", "site/assets", "site/capture"] {
        let mut stack = vec![root.join(sub)];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(text) = fs::read_to_string(&path) {
                    out.push((
                        path.strip_prefix(&root).unwrap().display().to_string(),
                        text,
                    ));
                }
            }
        }
    }
    out.push((
        "site/cover.html".to_owned(),
        read(&root.join("site/cover.html")),
    ));
    out
}

#[test]
fn nothing_private_or_personal_is_in_the_site_or_its_sources() {
    let repo = facts().repo;
    let mut found = Vec::new();
    for (name, text) in public_texts() {
        // The repository address names its owner; that is the one place the account name may be.
        let text = text.replace(&repo, "REPO");
        for word in PRIVATE_WORDS {
            if text.contains(word) {
                found.push(format!("{name} mentions {word}"));
            }
        }
        if text.contains("imshaid") {
            found.push(format!(
                "{name} names the account outside the repository address"
            ));
        }
        // Home folders: only the capture container's `/home/user`.
        for (at, _) in text.match_indices("/home/") {
            if !text[at..].starts_with("/home/user") {
                found.push(format!("{name} has a home folder other than /home/user"));
            }
        }
        for word in school_words(&text) {
            found.push(format!("{name} uses the word {word:?}"));
        }
        // The shape of an e-mail address, outside the source of the capture tools (they hold `git config`
        // lines with the made-up address of the fixture).
        if has_email_shape(&text) && !name.starts_with("site/capture/") {
            found.push(format!(
                "{name} holds something shaped like an e-mail address"
            ));
        }
        if has_id_shape(&text) {
            found.push(format!(
                "{name} holds something shaped like an identity number"
            ));
        }
        if !omsh_secrets::find(&text).is_empty() {
            found.push(format!(
                "{name} holds something the shell's secret rules would mask"
            ));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    // The checkers themselves. The shapes are put together here so that this file holds neither.
    let address = ["write to someone", "host.example"].join("@");
    assert!(has_email_shape(&address) && !has_email_shape("@media print"));
    let number = ["id 123", "45", "6789"].join("-");
    assert!(has_id_shape(&number) && !has_id_shape("on 2026-11-17, 1.0.0"));
    assert_eq!(school_words("The Course notes"), ["course"]);
    assert!(school_words("Yes, of course. A data stream.").is_empty());
    assert_eq!(school_words("a CSE lab"), ["CSE"]);
}

#[test]
fn the_new_site_does_not_link_pages_with_placeholders_or_internal_specs() {
    for name in page_names() {
        for node in nodes_of(&name) {
            if let Some(href) = html::attr(&node, "href") {
                assert!(!href.contains("report.md"), "{name} links {href}");
                assert!(!href.contains("UI_UPGRADE"), "{name} links {href}");
            }
        }
    }
    for placeholder in ["<AUTHOR", "<COURSE>", "<INSTRUCTOR>", "(fill in)"] {
        for (name, text) in public_texts() {
            assert!(!text.contains(placeholder), "{name} has {placeholder}");
        }
    }
}

// -- the cover says what the documentation says -----------------------------------------------

/// White space folded and Markdown marks taken out, in lower case, so a sentence of the cover can
/// be looked for in a Markdown file.
fn plain(text: &str) -> String {
    text.replace(['*', '`'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// What the cover says in its own words, each with the sentence of the documentation it rests on:
/// (the words on the cover, the file, the words in that file).
const CLAIMS: [(&str, &str, &str); 14] = [
    (
        "Asks before the dangerous ones.",
        "README.md",
        "A dangerous one shows what it would touch and asks",
    ),
    (
        "A Linux shell written in Rust.",
        "README.md",
        "written in Rust",
    ),
    (
        "It reads each line before it runs.",
        "README.md",
        "Every typed line is analyzed first",
    ),
    (
        "it shows what would be touched and waits for you",
        "README.md",
        "A dangerous one shows what it would touch and asks",
    ),
    (
        "Linux, x86_64 or aarch64, glibc 2.35 or newer",
        "README.md",
        "Linux, x86_64 or aarch64, glibc 2.35 or newer",
    ),
    (
        "Every line is read before it runs.",
        "README.md",
        "Every typed line is analyzed first",
    ),
    (
        "No network on the normal command path",
        "README.md",
        "No network access on the normal command path",
    ),
    ("and no telemetry", "README.md", "No telemetry"),
    (
        "Off until you run omsh ai setup.",
        "README.md",
        "AI is off until you set it up",
    ),
    ("omsh ai setup", "README.md", "(`omsh ai setup`)"),
    (
        "Nothing it suggests runs without a preview and your confirmation.",
        "README.md",
        "Nothing the AI suggests runs without a preview and your confirmation",
    ),
    ("Young:", "README.md", "It is young"),
    (
        "a POSIX-compatible subset",
        "README.md",
        "A POSIX-compatible subset",
    ),
    (
        "aarch64 was smoke-tested on a CI runner only",
        "CHANGELOG.md",
        "smoke-tested on a CI runner only",
    ),
];

#[test]
fn the_cover_says_what_the_docs_say() {
    let nodes = nodes_of("index.html");
    let page = plain(&html::text_of(&nodes));
    let mut wrong = Vec::new();
    for (said, file, basis) in CLAIMS {
        if !page.contains(&plain(said)) {
            wrong.push(format!("the cover no longer says: {said}"));
        }
        if !plain(&read(&repo_root().join(file))).contains(&plain(basis)) {
            wrong.push(format!("{file} no longer says: {basis}"));
        }
    }
    let headline_at = nodes.iter().position(|n| html::is_open(n, "h1")).unwrap();
    let headline: String = nodes[headline_at..]
        .iter()
        .take_while(|n| !matches!(n, Node::Close(name) if name == "h1"))
        .filter_map(|n| {
            if let Node::Text(t) = n {
                Some(t.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("");
    if plain(&headline) != plain("Asks before the dangerous ones.") {
        wrong.push(format!("the headline changed: {headline}"));
    }
    // The link of the cover's limits line goes to a section that exists in the guide.
    let guide = read(&repo_root().join("docs/user-guide.md"));
    if !guide.lines().any(|l| {
        l.starts_with('#') && plain(l).trim_start_matches('#').trim() == "known limitations"
    }) {
        wrong.push("docs/user-guide.md has no Known limitations heading".to_owned());
    }
    // No number the documentation does not have.
    let docs: String = [
        "README.md",
        "CHANGELOG.md",
        "docs/user-guide.md",
        "docs/commands.md",
        "docs/design.md",
    ]
    .iter()
    .map(|file| read(&repo_root().join(file)))
    .collect();
    // The terminal on the cover is a recording (checked with the captures), not cover prose.
    let mut in_terminal = false;
    for node in &nodes {
        if html::is_open(node, "figure") {
            in_terminal = true;
        } else if matches!(node, Node::Close(name) if name == "figure") {
            in_terminal = false;
        }
        let Node::Text(text) = node else { continue };
        if in_terminal {
            continue;
        }
        for word in text.split_whitespace() {
            let word = word.trim_matches(|c: char| !c.is_alphanumeric());
            if word.chars().any(|c| c.is_ascii_digit()) && !docs.contains(word) {
                wrong.push(format!("a number that is in no page of the docs: {word}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// -- regressions of the first design: the copy button, the selection, a phone -----------------

fn compact_css() -> String {
    read(&docs().join("assets/site.css"))
        .split_whitespace()
        .collect()
}

#[test]
fn the_copy_button_shows_one_label_at_a_time_and_keeps_its_width() {
    let css = compact_css();
    for rule in [
        ".cbtn .s-ok,.cbtn .s-fail{display:none}",
        ".cbtn.ok .s-idle,.cbtn.fail .s-idle{display:none}",
        ".cbtn.ok .s-ok,.cbtn.fail .s-fail{display:inline-flex",
        ".cbtn{position:relative;flex:none;width:112px",
    ] {
        let compact: String = rule.split_whitespace().collect();
        assert!(
            css.contains(&compact),
            "the style sheet lost the rule {rule}"
        );
    }
}

#[test]
fn the_selection_uses_the_accent_color_and_a_phone_gets_a_full_width_button() {
    let css = compact_css();
    assert!(css.contains("::selection{background:var(--accent);color:var(--accent-ink)}"));
    let narrow = css
        .split("@media(max-width:1040px){")
        .nth(1)
        .expect("no narrow layout");
    let narrow = &narrow[..narrow.find("@media").unwrap_or(narrow.len())];
    for needed in [
        ".bar{flex-direction:column}",
        ".cbtn{width:100%",
        ".line::after{content:\"\"",
    ] {
        let compact: String = needed.split_whitespace().collect();
        assert!(
            narrow.contains(&compact),
            "the narrow layout has no {needed}"
        );
    }
}

// -- regressions found in W6, in a browser -------------------------------------------------------

/// Every `width:` / `height:` of a fixed size over 360 px in the style sheet, without its rule.
fn fixed_sizes_over(limit: u32, css: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (i, _) in css.match_indices("width:") {
        let before = css[..i].chars().last();
        if matches!(before, Some('-' | 'a'..='z')) {
            continue; // max-width, min-width, border-width and the like
        }
        let value: String = css[i + 6..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        let rest = &css[i + 6 + value.len()..];
        if rest.starts_with("px") && value.parse::<u32>().is_ok_and(|n| n > limit) {
            found.push(css[i.saturating_sub(40)..i + 6 + value.len() + 2].to_owned());
        }
    }
    found
}

/// The cover's glow was 760 px wide: on a 390 px phone the page became 575 px wide (the body's
/// `overflow-x:hidden` does not stop a phone from zooming out to fit it).
#[test]
fn nothing_has_a_fixed_width_wider_than_a_phone() {
    let css = compact_css();
    let wide = fixed_sizes_over(360, &css);
    assert!(wide.is_empty(), "fixed widths over 360 px: {wide:?}");
    assert!(
        !fixed_sizes_over(360, "a{max-width:900px;border-width:400px}")
            .iter()
            .any(|_| true)
    );
    assert_eq!(fixed_sizes_over(360, ".g{width:760px}").len(), 1);
}

/// The copy button of a code block used to sit inside the `<pre>`, so reading the text at click
/// time copied the button's own label too (`... | shCopy`). The button now lives beside the block
/// in a box of its own; the text is still read once, before the handler exists.
#[test]
fn a_code_blocks_copy_text_is_read_before_its_button_is_added() {
    let site_js = without_comments(&scripts().remove(0).1);
    let block = &site_js[site_js.find("$$('pre.code')").expect("no code-block copy")..];
    let added = "box.appendChild(button)";
    let block = &block[..block.find(added).expect("no button") + added.len()];
    let read_at = block
        .find("pre.textContent")
        .expect("the text is not read first");
    let handler_at = block
        .find("addEventListener('click'")
        .expect("no click handler");
    assert!(
        read_at < handler_at,
        "the text is read inside the handler:\n{block}"
    );
    assert_eq!(block.matches("pre.textContent").count(), 1, "{block}");
    assert!(
        !block.contains("pre.appendChild"),
        "the button is back inside the block:\n{block}"
    );
}

/// On a 390 px phone a table of three or more columns squeezed its text into one or two letters
/// a line (Configuration, Start modes): such a table now scrolls sideways at a readable width,
/// and a two-column table lets its first-column code wrap instead.
#[test]
fn a_phone_gets_tables_it_can_read() {
    let css = compact_css();
    let narrow = css
        .split("@media(max-width:560px){")
        .nth(1)
        .expect("no phone layout");
    let narrow = &narrow[..narrow.find("@media").unwrap_or(narrow.len())];
    for needed in [
        "table:not(:has(th:nth-child(3)))td:first-childcode{white-space:normal}",
        ".tablewraptable:has(th:nth-child(3)){min-width:640px}",
        "table:has(th:nth-child(3))code{word-break:normal}",
    ] {
        assert!(narrow.contains(needed), "the phone layout has no {needed}");
    }
}

// -- regressions of the look redesign (what read as generated, and how it is kept fixed) ------------

/// The side navigation is a panel at the left edge, from the header to the bottom of the window,
/// with its own scroll. It once sat inside a centred box with empty space to its left.
#[test]
fn the_side_navigation_is_a_fixed_full_height_panel_at_the_left_edge() {
    let css = compact_css();
    let rule = &css[css
        .find(".side{position:fixed")
        .expect("the side is not fixed")..];
    let rule = &rule[..rule.find('}').unwrap()];
    for needed in ["left:0", "top:var(--top-h)", "bottom:0", "overflow:auto"] {
        assert!(rule.contains(needed), ".side lacks {needed}: {rule}");
    }
}

/// A Linux shell site draws no macOS window buttons, and a long command is never broken in the
/// middle of its URL: it stays on one line and scrolls when the window is narrower than it.
#[test]
fn terminals_have_no_traffic_lights_and_code_is_not_broken_mid_word() {
    let css = compact_css();
    assert!(
        !css.contains("tdots"),
        "the window dots are back in the CSS"
    );
    assert!(!css.contains("overflow-wrap:anywhere"));
    let pre = &css[css.find("pre.code{").unwrap()..];
    assert!(pre[..pre.find('}').unwrap()].contains("white-space:pre;"));
    for name in page_names() {
        assert!(
            !read(&docs().join(&name)).contains("tdots"),
            "{name} still has window dots"
        );
    }
}

/// The theme control is one fixed-size button with three distinct icons (system, light, dark),
/// on the cover and on every page; `site.js` shows one and writes its accessible name. Its
/// size never depends on a label.
#[test]
fn the_theme_button_has_three_icons_and_a_fixed_size() {
    for name in page_names() {
        let raw = read(&docs().join(&name));
        let button = &raw[raw
            .find("id=\"theme-toggle\"")
            .unwrap_or_else(|| panic!("{name}: no theme button"))..];
        let button = &button[..button.find("</button>").unwrap()];
        for icon in ["ti ti-auto", "ti ti-light", "ti ti-dark"] {
            assert!(
                button.contains(icon),
                "{name}: the theme button lacks {icon}"
            );
        }
        assert!(button.contains("aria-label="), "{name}: no accessible name");
    }
    let css = compact_css();
    assert!(css.contains(".btn.icon{justify-content:center;width:32px;height:32px"));
    let js = without_comments(&scripts().remove(0).1);
    for label in ["Theme: system.", "Theme: light.", "Theme: dark."] {
        assert!(js.contains(label), "site.js lost the label {label}");
    }
    assert!(js.contains("setAttribute('aria-label', THEME_LABELS[theme()])"));
}

/// Nothing on the site moves when the pointer is over it, and every transition uses the two
/// durations and the one curve of the style sheet.
#[test]
fn hovering_moves_nothing_and_motion_uses_the_shared_tokens() {
    let css = compact_css();
    let mut rest = css.as_str();
    while let Some(at) = rest.find(":hover{") {
        let tail = &rest[at..];
        let rule = &tail[..tail.find('}').unwrap()];
        assert!(
            !rule.contains("transform") && !rule.contains("translate"),
            "a hover rule moves its element: {rule}"
        );
        rest = &tail[1..];
    }
    let mut rest = css.as_str();
    while let Some(at) = rest.find("transition:") {
        let tail = &rest[at..];
        let decl = &tail[..tail.find([';', '}']).unwrap()];
        assert!(
            decl.contains("var(--t-fast)") || decl.contains("var(--t-med)"),
            "a transition with its own duration: {decl}"
        );
        assert!(
            decl.contains("var(--ease)"),
            "a transition without the shared curve: {decl}"
        );
        rest = &tail[1..];
    }
}

/// The marker of the current page is a real element, so the browser can slide it between pages.
#[test]
fn the_current_page_has_one_marker_in_the_side_navigation() {
    for name in page_names().into_iter().filter(|n| n != "index.html") {
        let raw = read(&docs().join(&name));
        assert_eq!(raw.matches("class=\"mk\"").count(), 1, "{name}");
        assert_eq!(raw.matches("aria-current=\"page\"").count(), 1, "{name}");
    }
}

// -- regressions of the cover polish ---------------------------------------------------------------

/// The cover is one quiet centered column, as the first site was: headline, one sentence, the
/// install box, three claims. No terminal and no buttons on it (the docs pages have the terminals),
/// and the footer sits at the bottom of the window, so there is no empty strip under it.
#[test]
fn the_cover_is_one_quiet_centered_column_with_no_empty_strip_at_the_bottom() {
    let raw = read(&docs().join("index.html"));
    assert!(!raw.contains("<figure"), "the cover has a terminal");
    assert!(!raw.contains("class=\"actions\""), "the cover has buttons");
    let css = compact_css();
    assert!(css.contains(
        ".hero{--gap:var(--s5);flex:1;width:100%;max-width:var(--page);margin:0auto;padding:var(--gap)var(--gutter)var(--s5);display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center}"
    ));
    assert!(css.contains("body.cover{min-height:100vh;display:flex;flex-direction:column}"));
    // A tall window: the spare height goes into the gaps above the last line (capped), and the
    // space under the last line stays fixed, so the footer does not float away from it.
    assert!(css.contains(
        "@media(min-width:961px)and(min-height:760px){.hero{--gap:clamp(var(--s5),calc((100vh-618px)/3),200px)}"
    ));
    assert!(
        !css.contains("grid-template-areas"),
        "the cover grid is back"
    );
}

/// The three claims sit side by side, one column each, and stack on a narrow window.
#[test]
fn the_three_claims_are_three_columns_that_stack_on_a_narrow_window() {
    let raw = read(&docs().join("index.html"));
    assert_eq!(raw.matches("<li><h2>").count(), 3);
    let css = compact_css();
    assert!(css.contains("grid-template-columns:repeat(3,minmax(0,1fr))"));
    assert!(css.contains("@media(max-width:820px){.claims{grid-template-columns:minmax(0,1fr)"));
}

/// The install box has the light that follows the pointer, as on the first site: a one pixel ring
/// just outside the border (240 px light, fully lit while the pointer is over the box), only with a
/// mouse (not on touch), only when motion is allowed (not under `prefers-reduced-motion` and not
/// when the visitor turned animations off). The box has no hover or focus border of its own.
#[test]
fn the_install_bar_light_follows_a_mouse_only_when_motion_is_allowed() {
    let raw = read(&docs().join("index.html"));
    assert!(raw.contains(
        "<div class=\"barwrap\" id=\"barwrap\">\n<div class=\"spot\" id=\"spot\"></div>"
    ));
    let css = compact_css();
    assert!(
        css.contains(".spot{display:none;"),
        "it is off unless a media query turns it on"
    );
    assert!(css.contains(
        "@media(hover:hover)and(pointer:fine)and(prefers-reduced-motion:no-preference){:root:not([data-motion=off]).spot{display:block}:root:not([data-motion=off]).barwrap:hover.spot{opacity:1}}"
    ));
    assert!(css.contains(
        "radial-gradient(240pxcircleatvar(--mx,50%)var(--my,50%),var(--accent),transparent65%)"
    ));
    for border in [
        ".bar:hover",
        ".bar:focus",
        ".bar:focus-within",
        ".bar:focus-visible",
    ] {
        assert!(!css.contains(border), "the install box has a {border} rule");
    }
    assert!(css.contains(".cbtn:focus-visible{outline:0}"));
    let js = without_comments(&scripts().remove(0).1);
    assert!(js.contains("(hover: hover) and (pointer: fine)"));
    assert!(js.contains("if (!motionOn()) return;"));
}

/// Links to other sites open in a new tab, safely; links inside the site stay in the same tab.
#[test]
fn outside_links_open_in_a_new_tab_and_inside_links_stay() {
    let mut outside = 0;
    for name in page_names() {
        for node in &nodes_of(&name) {
            let Node::Open(element, _) = node else {
                continue;
            };
            let target = html::attr(node, "target");
            if element != "a" {
                assert!(target.is_none(), "{name}: <{element}> has a target");
                continue;
            }
            let href = html::attr(node, "href").unwrap_or("");
            if href.starts_with("https://") {
                outside += 1;
                assert_eq!(target, Some("_blank"), "{name}: {href}");
                assert_eq!(
                    html::attr(node, "rel"),
                    Some("noopener noreferrer"),
                    "{name}: {href}"
                );
            } else {
                assert!(target.is_none(), "{name}: {href} is inside the site");
            }
        }
    }
    assert!(outside > 30, "the pages have outside links: {outside}");
    // The cover's own: Releases, GitHub, the limits and the source.
    let cover = read(&docs().join("index.html"));
    assert!(
        cover
            .matches("target=\"_blank\" rel=\"noopener noreferrer\"")
            .count()
            >= 4
    );
}

/// The gaps between the blocks of the cover come from one scale (8, 16, 24, 32, 48, 64 px),
/// so the list, the "Young" line and the footer are spaced by the same few steps.
#[test]
fn the_cover_spacing_comes_from_one_scale() {
    let css = compact_css();
    for token in [
        "--s1:8px",
        "--s2:16px",
        "--s3:24px",
        "--s4:32px",
        "--s5:48px",
        "--s6:64px",
    ] {
        assert!(css.contains(token), "the scale lost {token}");
    }
    let cover = &css
        [css.find("body.cover{").expect("no cover rules")..css.find("@keyframesblink").unwrap()];
    for selector in [".install{", ".claims{", ".young{", ".cover-foot{", ".hero{"] {
        let rule = &cover[cover
            .find(selector)
            .unwrap_or_else(|| panic!("no {selector}"))..];
        let rule = &rule[..rule.find('}').unwrap()];
        assert!(
            rule.contains("var(--s") || rule.contains("var(--gap)"),
            "{selector} does not use the scale: {rule}"
        );
    }
    // The only gaps written as bare pixels are the hairline border and the button's own padding.
    for bad in [
        "margin-top:40px",
        "margin:28px",
        "padding:22px",
        "gap:30px",
        "margin-top:56px",
    ] {
        assert!(!cover.contains(bad), "an off-scale gap came back: {bad}");
    }
}

/// The install bar answers a copy with colors only, like the copy button of a code block: a green
/// border and "Copied". It has no hover border (the pointer light has its own test); the code blocks
/// keep theirs. The sweep stays gone.
#[test]
fn the_install_bar_and_the_code_blocks_give_the_same_quiet_feedback() {
    let css = compact_css();
    for rule in [
        ".bar:has(.cbtn.ok){border-color:var(--ok)",
        ".codebox:hover{border-color:var(--muted)}",
        ".codebox:has(.copy-code.ok){border-color:var(--ok)}",
        ".copy-code.ok{color:var(--ok)}",
    ] {
        assert!(css.contains(rule), "the style sheet lost {rule}");
    }
    for gone in [".sweep", "spotlight"] {
        assert!(!css.contains(gone), "{gone} is back");
    }
    let js = without_comments(&scripts().remove(0).1);
    assert!(js.contains("button.classList.toggle('ok', ok)"));
}
