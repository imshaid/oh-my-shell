//! The page shell: head, header, side navigation, the "on this page" list, previous and next
//! links, and the footer with the privacy promise.
//!
//! Nothing here is scripted. The page works without JavaScript; `assets/site.js` adds the search,
//! the theme button, the terminal player and the copy buttons on top, and the controls it needs
//! are written `hidden` until it runs.

use crate::html::escape;
use crate::page::{Facts, Page};

/// The groups of the side navigation, in order. A page names its group in its header.
pub const GROUPS: [&str; 6] = [
    "Get started",
    "Using the shell",
    "Safety",
    "AI",
    "Reference",
    "Help",
];

/// The fonts that are loaded early, because the first paint needs them.
const PRELOAD: [&str; 2] = [
    "fonts/omsh-serif-latin-400-normal.woff2",
    "fonts/jetbrains-mono-latin-400-normal.woff2",
];

/// The three things the footer says about this site, in one place so the cover and the pages
/// cannot drift apart.
fn promise(facts: &Facts) -> String {
    format!(
        "<p class=\"promise\" id=\"privacy\">No tracking, no cookies, nothing loaded from another host. \
If you change them, the theme, the animations and the replay speed are remembered in this \
browser only (<code>localStorage</code>, the keys <code>omsh-theme</code>, <code>omsh-motion</code> \
and <code>omsh-speed</code>); nothing is sent anywhere. Without JavaScript every page and every \
terminal is shown in full.</p>\n\
<p class=\"promise\">Typefaces: Omsh Serif (a subset of Source Serif 4 by Adobe, renamed as its license asks) and \
JetBrains Mono, served from this site under the SIL Open Font License \
(<a href=\"fonts/LICENSE-Omsh-Serif.txt\">Omsh Serif</a>, \
<a href=\"fonts/LICENSE-JetBrains-Mono.txt\">JetBrains Mono</a>). \
Oh My Shell is MIT-licensed; <a class=\"ext\" href=\"{repo}\">the source is on GitHub</a>.</p>\n",
        repo = facts.repo
    )
}

/// Icons are drawn with `path` only (the build allows no other drawing element) and are shared by
/// every header, so the docs pages and the cover cannot drift apart.
const ICON_ATTRS: &str = "width=\"16\" height=\"16\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\"";

/// The three states of the theme button: follow the system, light, dark. `site.js` shows one of
/// them (`data-state` on the button) and writes the accessible name; the page is hidden-safe
/// without it because the whole button stays `hidden` until the script runs.
#[must_use]
pub fn theme_icons() -> String {
    format!(
        "<svg class=\"ti ti-auto\" {ICON_ATTRS}><path d=\"M2.5 3h11a1 1 0 0 1 1 1v6.5a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM5.5 14h5M8 11.5V14\"/></svg>\
<svg class=\"ti ti-light\" {ICON_ATTRS}><path d=\"M8 5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM8 1v1.5M8 13.5V15M1 8h1.5M13.5 8H15M3.1 3.1l1 1M11.9 11.9l1 1M3.1 12.9l1-1M11.9 4.1l1-1\"/></svg>\
<svg class=\"ti ti-dark\" {ICON_ATTRS}><path d=\"M13.5 9.6A5.6 5.6 0 0 1 6.4 2.5a5.6 5.6 0 1 0 7.1 7.1z\"/></svg>"
    )
}

#[must_use]
pub fn search_icon() -> String {
    format!(
        "<svg class=\"si\" {ICON_ATTRS}><path d=\"M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zM10.4 10.4 14 14\"/></svg>"
    )
}

/// The header buttons that are the same on every page.
fn header_tools() -> String {
    format!(
        "<button type=\"button\" class=\"field\" id=\"search-open\" aria-label=\"Search the documentation\" hidden>{}<span>Search</span><kbd>/</kbd></button>\n\
<button type=\"button\" class=\"btn icon\" id=\"theme-toggle\" aria-label=\"Change the theme\" hidden>{}</button>\n",
        search_icon(),
        theme_icons()
    )
}

fn head(title: &str, description: &str, class: &str) -> String {
    let mut out =
        String::from("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    out.push_str(&format!("<title>{}</title>\n", escape(title)));
    out.push_str(&format!(
        "<meta name=\"description\" content=\"{}\">\n",
        escape(description)
    ));
    out.push_str("<meta name=\"color-scheme\" content=\"light dark\">\n");
    out.push_str("<link rel=\"icon\" href=\"assets/favicon.svg\" type=\"image/svg+xml\">\n");
    for font in PRELOAD {
        out.push_str(&format!(
            "<link rel=\"preload\" href=\"{font}\" as=\"font\" type=\"font/woff2\" crossorigin>\n"
        ));
    }
    out.push_str("<link rel=\"stylesheet\" href=\"assets/site.css\">\n");
    // Blocking on purpose and tiny: it sets the theme before the first paint (no flash).
    out.push_str("<script src=\"assets/theme.js\"></script>\n");
    out.push_str(&format!("</head>\n<body class=\"{class}\">\n"));
    out
}

fn top_bar(facts: &Facts, current: &str) -> String {
    format!(
        "<header class=\"top\">\n\
<button type=\"button\" class=\"btn icon\" id=\"nav-toggle\" aria-controls=\"sidebar\" aria-expanded=\"false\" aria-label=\"Open the menu\" hidden><svg {ICON_ATTRS}><path d=\"M2 4h12M2 8h12M2 12h12\"/></svg></button>\n\
<a class=\"brand\" href=\"index.html\"><span class=\"mark\">\u{276f}</span><span class=\"name\">Oh My Shell</span><span class=\"ver\">{version}</span></a>\n\
<div class=\"top-actions\">\n\
<a class=\"navlink\" href=\"{repo}/releases\">Releases</a>\n\
<a class=\"navlink\" href=\"{repo}\">GitHub</a>\n\
{tools}\
</div>\n\
</header>\n\
<div class=\"progress\" id=\"progress\"></div>\n{current}",
        version = escape(&facts.version),
        repo = facts.repo,
        tools = header_tools(),
        current = if current.is_empty() {
            String::new()
        } else {
            format!("<!-- {current} -->\n")
        }
    )
}

/// The side navigation: groups in their order, pages in theirs.
fn side(pages: &[&Page], current: &str) -> String {
    let mut out =
        String::from("<nav id=\"sidebar\" class=\"side\" aria-label=\"Documentation\">\n");
    for group in GROUPS {
        let members: Vec<&&Page> = pages.iter().filter(|page| page.group == group).collect();
        if members.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "<div class=\"side-group\"><p class=\"side-title\">{}</p><ul>\n",
            escape(group)
        ));
        for page in members {
            // The marker is a real element so the browser can slide it from the old page's
            // position to the new one when it supports cross-document view transitions.
            let (here, mark) = if page.slug == current {
                (" aria-current=\"page\"", "<span class=\"mk\"></span>")
            } else {
                ("", "")
            };
            out.push_str(&format!(
                "<li><a href=\"{}.html\"{here}>{mark}{}</a></li>\n",
                page.slug,
                escape(&page.title)
            ));
        }
        out.push_str("</ul></div>\n");
    }
    out.push_str("</nav>\n");
    out
}

fn rail(page: &Page) -> String {
    if page.headings.is_empty() {
        return "<aside class=\"rail\" aria-label=\"On this page\"></aside>\n".to_owned();
    }
    let mut out = String::from(
        "<aside class=\"rail\" aria-label=\"On this page\"><p class=\"rail-title\">On this page</p><ul>\n",
    );
    for heading in &page.headings {
        out.push_str(&format!(
            "<li class=\"l{}\"><a href=\"#{}\">{}</a></li>\n",
            heading.level,
            heading.id,
            escape(&heading.text)
        ));
    }
    out.push_str("</ul></aside>\n");
    out
}

fn prev_next(prev: Option<&Page>, next: Option<&Page>) -> String {
    let mut out = String::from("<nav class=\"pager\" aria-label=\"Previous and next page\">\n");
    match prev {
        Some(page) => out.push_str(&format!(
            "<a class=\"prev\" rel=\"prev\" href=\"{}.html\"><span>Previous</span>{}</a>\n",
            page.slug,
            escape(&page.title)
        )),
        None => out.push_str("<span></span>\n"),
    }
    if let Some(page) = next {
        out.push_str(&format!(
            "<a class=\"next\" rel=\"next\" href=\"{}.html\"><span>Next</span>{}</a>\n",
            page.slug,
            escape(&page.title)
        ));
    }
    out.push_str("</nav>\n");
    out
}

fn foot(facts: &Facts) -> String {
    format!(
        "<footer class=\"foot\">\n<div class=\"prefs\" id=\"prefs\"></div>\n{}</footer>\n<script src=\"assets/site.js\" defer></script>\n</body>\n</html>\n",
        promise(facts)
    )
}

/// `pages` in the order of the navigation: by group, then by number.
#[must_use]
pub fn in_order(pages: &[Page]) -> Vec<&Page> {
    let mut sorted: Vec<&Page> = pages.iter().collect();
    sorted.sort_by_key(|page| {
        (
            GROUPS
                .iter()
                .position(|g| *g == page.group)
                .unwrap_or(usize::MAX),
            page.order,
            page.slug.clone(),
        )
    });
    sorted
}

/// One documentation page.
#[must_use]
pub fn doc_page(facts: &Facts, ordered: &[&Page], index: usize) -> String {
    let page = ordered[index];
    let prev = index.checked_sub(1).map(|i| ordered[i]);
    let next = ordered.get(index + 1).copied();
    let mut out = head(
        &format!("{} \u{b7} Oh My Shell", page.title),
        &page.description,
        "doc",
    );
    out.push_str("<a class=\"skip\" href=\"#main\">Skip to the content</a>\n");
    out.push_str(&top_bar(facts, ""));
    out.push_str("<div class=\"frame\">\n");
    out.push_str(&side(ordered, &page.slug));
    out.push_str("<main id=\"main\" class=\"content\">\n<article>\n");
    out.push_str(&format!(
        "<p class=\"eyebrow\">{}</p>\n<h1>{}</h1>\n<p class=\"lede\">{}</p>\n",
        escape(&page.group),
        escape(&page.title),
        escape(&page.description)
    ));
    out.push_str(&page.html);
    out.push_str("</article>\n");
    out.push_str(&prev_next(prev, next));
    out.push_str("</main>\n");
    out.push_str(&rail(page));
    out.push_str("</div>\n");
    out.push_str(&foot(facts));
    out
}

/// The cover. `source` is `site/cover.html`; `{{start}}` is the first page of the docs.
#[must_use]
pub fn cover(facts: &Facts, source: &str, start: &str) -> String {
    let mut out = head(
        "Oh My Shell",
        "A Linux shell written in Rust. It asks before the dangerous ones.",
        "cover",
    );
    let body = source
        .replace("{{version}}", &escape(&facts.version))
        .replace("{{repo}}", &facts.repo)
        .replace("{{install}}", &escape(&facts.install))
        .replace("{{search_icon}}", &search_icon())
        .replace("{{theme_icons}}", &theme_icons())
        .replace("{{start}}", start);
    out.push_str(&body);
    // The cover says the promise in one line and links to the full note, which every page keeps.
    out.push_str(&format!(
        "<footer class=\"foot cover-foot\">\n<p class=\"young\">Young: a POSIX-compatible subset, and aarch64 was smoke-tested on a CI runner only. <a href=\"{repo}/blob/main/docs/user-guide.md#known-limitations\">The limits</a></p>\n<p class=\"promise\">No tracking, no cookies, nothing loaded from another host. \
<a href=\"{start}#privacy\">Privacy</a> \u{b7} MIT-licensed \u{b7} <a class=\"ext\" href=\"{repo}\">Source on GitHub</a></p>\n</footer>\n<script src=\"assets/site.js\" defer></script>\n</body>\n</html>\n",
        repo = facts.repo
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(slug: &str, group: &str, order: u32) -> Page {
        Page {
            slug: slug.to_owned(),
            title: slug.to_owned(),
            description: "d".to_owned(),
            group: group.to_owned(),
            order,
            html: "<p>x</p>".to_owned(),
            headings: Vec::new(),
            captures: Vec::new(),
        }
    }

    fn facts() -> Facts {
        Facts {
            version: "1.2.3".to_owned(),
            repo: "https://example.invalid/r".to_owned(),
            install: "x".to_owned(),
        }
    }

    #[test]
    fn pages_are_ordered_by_group_then_number() {
        let pages = vec![
            page("c", "Safety", 1),
            page("b", "Get started", 20),
            page("a", "Get started", 10),
        ];
        let order: Vec<&str> = in_order(&pages).iter().map(|p| p.slug.as_str()).collect();
        assert_eq!(order, ["a", "b", "c"]);
    }

    #[test]
    fn previous_and_next_follow_the_navigation() {
        let pages = vec![
            page("a", "Get started", 1),
            page("b", "Get started", 2),
            page("c", "Safety", 1),
        ];
        let ordered = in_order(&pages);
        let middle = doc_page(&facts(), &ordered, 1);
        assert!(middle.contains("rel=\"prev\" href=\"a.html\""));
        assert!(middle.contains("rel=\"next\" href=\"c.html\""));
        let first = doc_page(&facts(), &ordered, 0);
        assert!(!first.contains("rel=\"prev\""));
        let last = doc_page(&facts(), &ordered, 2);
        assert!(!last.contains("rel=\"next\""));
        assert!(middle.contains("aria-current=\"page\"><span class=\"mk\"></span>b</a>"));
    }
}
