//! Page sources: `site/pages/NN-slug.html`.
//!
//! A source is a small header, a line with three dashes, and an HTML fragment:
//!
//! ```text
//! title: Quick start
//! description: One sentence, used in the page head and in search results.
//! group: Get started
//! ---
//! <p>Text with <code>code</code>.</p>
//! ```
//!
//! The number in the file name is the order of the page inside the site; the part after it is the
//! file name of the page (`01-quick-start.html` becomes `quick-start.html`). A line that starts
//! with `@term` puts a terminal capture in the page:
//!
//! ```text
//! @term first-run 3-9 | A caption.
//! ```
//!
//! (`first-run` is `site/captures/first-run.ansi`; the rows `3-9` are optional, and `1-4,6-9`
//! leaves row 5 out; the caption is optional.) `{{version}}`, `{{repo}}` and `{{install}}` are replaced by the version of the
//! workspace, the address of the repository and the install command. Every `<h2>` and `<h3>`
//! gets an `id` made from its text and a link to itself.

use std::collections::BTreeMap;

use crate::html::{self, escape};
use crate::term::{self, Capture};

/// A heading of a page, for the "on this page" list and for search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub id: String,
    pub text: String,
}

/// A page of the site, ready to be put in the layout.
#[derive(Debug, Clone)]
pub struct Page {
    /// The file name without `.html`.
    pub slug: String,
    pub title: String,
    pub description: String,
    pub group: String,
    pub order: u32,
    /// The body: HTML with ids on the headings and the terminals in place.
    pub html: String,
    pub headings: Vec<Heading>,
    /// The captures this page shows.
    pub captures: Vec<String>,
}

/// The facts the `{{...}}` words stand for.
#[derive(Debug, Clone)]
pub struct Facts {
    pub version: String,
    pub repo: String,
    pub install: String,
}

/// The id GitHub-style pages use for a heading: lower case, letters and digits, other runs of
/// characters become one `-`.
#[must_use]
pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            dash = true;
        }
    }
    out
}

/// Reads one source file.
///
/// # Errors
/// A bad header, a bad directive, a capture that does not exist or a heading that cannot be used.
pub fn load(
    file_name: &str,
    text: &str,
    facts: &Facts,
    captures: &BTreeMap<String, Capture>,
) -> Result<Page, String> {
    let stem = file_name
        .strip_suffix(".html")
        .ok_or_else(|| format!("{file_name}: a page source ends in .html"))?;
    let (number, slug) = stem
        .split_once('-')
        .ok_or_else(|| format!("{file_name}: the name is NN-slug.html"))?;
    let order: u32 = number
        .parse()
        .map_err(|_| format!("{file_name}: {number:?} is not a number"))?;
    if slug.is_empty()
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!(
            "{file_name}: the slug must be lower-case letters, digits and -"
        ));
    }
    let (header, body) = text
        .split_once("\n---\n")
        .ok_or_else(|| format!("{file_name}: no line with three dashes after the header"))?;
    let mut title = None;
    let mut description = None;
    let mut group = None;
    for line in header.lines() {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("{file_name}: a header line is `key: value`"))?;
        let value = value.trim().to_owned();
        match key.trim() {
            "title" => title = Some(value),
            "description" => description = Some(value),
            "group" => group = Some(value),
            other => return Err(format!("{file_name}: unknown header {other:?}")),
        }
    }
    let need = |value: Option<String>, name: &str| {
        value.ok_or_else(|| format!("{file_name}: the header has no `{name}`"))
    };
    let mut used = Vec::new();
    let expanded = expand(file_name, body, facts, captures, &mut used)?;
    let (html, headings) = number_headings(file_name, &expanded)?;
    let nodes = html::parse(&html).map_err(|error| format!("{file_name}: {error}"))?;
    html::check_balanced(&nodes).map_err(|error| format!("{file_name}: {error}"))?;
    Ok(Page {
        slug: slug.to_owned(),
        title: need(title, "title")?,
        description: need(description, "description")?,
        group: need(group, "group")?,
        order,
        html,
        headings,
        captures: used,
    })
}

/// The directives and the `{{...}}` words.
fn expand(
    file: &str,
    body: &str,
    facts: &Facts,
    captures: &BTreeMap<String, Capture>,
    used: &mut Vec<String>,
) -> Result<String, String> {
    let mut out = String::new();
    for line in body.lines() {
        let line = line
            .replace("{{version}}", &facts.version)
            .replace("{{repo}}", &facts.repo)
            .replace("{{install}}", &escape(&facts.install));
        if let Some(rest) = line.strip_prefix("@term ") {
            let (html, name) = term_line(file, rest, captures)?;
            out.push_str(&html);
            used.push(name);
        } else if let Some(name) = line.strip_prefix("@gen ") {
            out.push_str(
                &crate::reference::generate(name.trim())
                    .map_err(|error| format!("{file}: {error}"))?,
            );
        } else if line.starts_with('@') {
            return Err(format!("{file}: unknown directive {line:?}"));
        } else {
            out.push_str(&line);
        }
        out.push('\n');
    }
    if out.contains("{{") {
        return Err(format!("{file}: a {{{{ ... }}}} word that is not known"));
    }
    Ok(out)
}

/// One `@term NAME [ROWS] [loop] | caption` line: the terminal's HTML and the name of its capture.
fn term_line(
    file: &str,
    rest: &str,
    captures: &BTreeMap<String, Capture>,
) -> Result<(String, String), String> {
    let (spec, caption) = rest.split_once(" | ").unwrap_or((rest, ""));
    let mut words = spec.split_whitespace().peekable();
    let name = words
        .next()
        .ok_or_else(|| format!("{file}: @term has no name"))?;
    let ranges = match words.next_if(|word| *word != "loop") {
        None => Vec::new(),
        Some(ranges) => parse_ranges(ranges).ok_or_else(|| {
            format!("{file}: @term {name}: {ranges:?} is not row ranges such as 3-9 or 1-4,6-17")
        })?,
    };
    let looped = words.next_if_eq(&"loop").is_some();
    if words.next().is_some() {
        return Err(format!("{file}: @term {name}: too many words before the |"));
    }
    let capture = captures
        .get(name)
        .ok_or_else(|| format!("{file}: there is no capture {name}"))?;
    let html = term::render_with(capture, &ranges, caption.trim(), looped)
        .map_err(|error| format!("{file}: @term {name}: {error}"))?;
    Ok((html, name.to_owned()))
}

/// The `@term` lines of the cover source, and nothing else: the cover has its own words
/// (`{{start}}` and the like) that `layout::cover` fills in.
///
/// # Errors
/// A `@term` line that names no capture or has bad row ranges.
pub fn expand_terms(
    file: &str,
    source: &str,
    captures: &BTreeMap<String, Capture>,
) -> Result<String, String> {
    let mut out = String::new();
    for line in source.lines() {
        match line.strip_prefix("@term ") {
            Some(rest) => out.push_str(&term_line(file, rest, captures)?.0),
            None => out.push_str(line),
        }
        out.push('\n');
    }
    Ok(out)
}

fn parse_ranges(text: &str) -> Option<Vec<(usize, usize)>> {
    text.split(',')
        .map(|part| {
            let (from, to) = part.split_once('-')?;
            Some((from.parse().ok()?, to.parse().ok()?))
        })
        .collect()
}

/// Gives every `<h2>` and `<h3>` an id and a link to itself, and lists them.
fn number_headings(file: &str, body: &str) -> Result<(String, Vec<Heading>), String> {
    let mut out = String::new();
    let mut headings: Vec<Heading> = Vec::new();
    let mut rest = body;
    loop {
        let next = ["<h2", "<h3"]
            .iter()
            .filter_map(|tag| rest.find(tag).map(|at| (at, *tag)))
            .min_by_key(|(at, _)| *at);
        let Some((at, tag)) = next else {
            out.push_str(rest);
            return Ok((out, headings));
        };
        out.push_str(&rest[..at]);
        rest = &rest[at + tag.len()..];
        let level: u8 = if tag == "<h2" { 2 } else { 3 };
        let inner_start = rest.strip_prefix('>').ok_or_else(|| {
            format!(
                "{file}: a heading with attributes; write a plain <{}>",
                &tag[1..]
            )
        })?;
        let close = format!("</h{level}>");
        let end = inner_start
            .find(&close)
            .ok_or_else(|| format!("{file}: a heading that is never closed"))?;
        let inner = &inner_start[..end];
        rest = &inner_start[end + close.len()..];
        let text = html::text_of(
            &html::parse(inner).map_err(|error| format!("{file}: heading {inner:?}: {error}"))?,
        );
        let id = slugify(&text);
        if id.is_empty() {
            return Err(format!("{file}: a heading with no letters: {inner:?}"));
        }
        if headings.iter().any(|heading| heading.id == id) {
            return Err(format!("{file}: two headings make the id {id:?}"));
        }
        out.push_str(&format!(
            "<h{level} id=\"{id}\">{inner}<a class=\"anchor\" href=\"#{id}\" aria-label=\"Link to this section\">#</a></h{level}>"
        ));
        headings.push(Heading { level, id, text });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts {
            version: "9.9.9".to_owned(),
            repo: "https://example.invalid/r".to_owned(),
            install: "curl x | sh".to_owned(),
        }
    }

    fn captures() -> BTreeMap<String, Capture> {
        let mut map = BTreeMap::new();
        map.insert(
            "demo".to_owned(),
            term::parse("%title demo\n%cols 20\nt2|$ ls\n.|a b\n").unwrap(),
        );
        map
    }

    const SOURCE: &str = "title: T\ndescription: D\ngroup: G\n---\n<h2>One <code>x</code></h2>\n<p>v {{version}}</p>\n<h3>Sub part</h3>\n@term demo 1-2 | Cap\n";

    #[test]
    fn the_cover_gets_its_terminals_and_keeps_its_own_words() {
        let source = "<a href=\"{{start}}\">x</a>\n@term demo | On the cover\n<p>y</p>\n";
        let html = expand_terms("cover.html", source, &captures()).unwrap();
        assert!(html.contains("{{start}}"), "{html}");
        assert!(html.contains("<figure class=\"term\""));
        assert!(html.contains("<figcaption>On the cover</figcaption>"));
        assert!(html.ends_with("<p>y</p>\n"));
        let bad = expand_terms("cover.html", "@term nope\n", &captures()).unwrap_err();
        assert!(bad.contains("there is no capture nope"), "{bad}");
    }

    #[test]
    fn a_looped_term_line_has_no_controls_marker_or_caption() {
        let (html, name) = term_line("p.html", "demo loop | ignored", &captures()).unwrap();
        assert_eq!(name, "demo");
        assert!(html.contains("<figure class=\"term loop\""));
        assert!(!html.contains("figcaption"));
        let (html, _) = term_line("p.html", "demo 1-1 loop", &captures()).unwrap();
        assert!(html.contains("term loop"));
        assert!(term_line("p.html", "demo 1-1 loop extra", &captures()).is_err());
    }

    #[test]
    fn a_source_becomes_a_page() {
        let page = load("03-demo-page.html", SOURCE, &facts(), &captures()).unwrap();
        assert_eq!((page.slug.as_str(), page.order), ("demo-page", 3));
        assert_eq!(page.title, "T");
        assert!(
            page.html
                .contains("<h2 id=\"one-x\">One <code>x</code><a class=\"anchor\"")
        );
        assert!(page.html.contains("v 9.9.9"));
        assert!(page.html.contains("<figure class=\"term\""));
        assert_eq!(
            page.headings
                .iter()
                .map(|h| (h.level, h.id.as_str()))
                .collect::<Vec<_>>(),
            [(2, "one-x"), (3, "sub-part")]
        );
        assert_eq!(page.captures, ["demo"]);
    }

    #[test]
    fn mistakes_are_named() {
        let bad = |text: &str| load("01-a.html", text, &facts(), &captures()).unwrap_err();
        assert!(bad("title: T\n---\n<p>x</p>\n").contains("description"));
        assert!(
            bad("title: T\ndescription: D\ngroup: G\n---\n@term nope\n")
                .contains("no capture nope")
        );
        assert!(
            bad("title: T\ndescription: D\ngroup: G\n---\n@term demo 1-9\n").contains("outside")
        );
        assert!(
            bad("title: T\ndescription: D\ngroup: G\n---\n@what\n").contains("unknown directive")
        );
        assert!(bad("title: T\ndescription: D\ngroup: G\n---\n{{nope}}\n").contains("not known"));
        assert!(
            bad("title: T\ndescription: D\ngroup: G\n---\n<h2>A</h2><h2>A</h2>\n")
                .contains("two headings")
        );
        assert!(
            bad("title: T\ndescription: D\ngroup: G\n---\n<h2 id=\"x\">A</h2>\n")
                .contains("attributes")
        );
        assert!(
            bad("title: T\ndescription: D\ngroup: G\n---\n<div><p>x</div>\n").contains("closes")
        );
        assert!(load("x.html", SOURCE, &facts(), &captures()).is_err());
        assert!(load("01-Bad.html", SOURCE, &facts(), &captures()).is_err());
    }

    #[test]
    fn slugs_follow_the_github_rule() {
        assert_eq!(slugify("What is `omsh ai`?"), "what-is-omsh-ai");
        assert_eq!(slugify("  --A  b--"), "a-b");
    }
}
