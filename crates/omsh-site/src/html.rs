//! A strict reader for the HTML this generator writes (and the page sources it is given).
//!
//! It is strict on purpose. Attribute values must be in double quotes (a bare word such as
//! `hidden` is fine), the only entities are `&amp;`, `&lt;`, `&gt;`, `&quot;` and `&#39;`, and
//! anything else is an error, so markup the checks do not know cannot slip through. The tests
//! read every generated page with it, and the build reads every page source with it before a
//! file is written.

/// One piece of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// An opening tag with its attributes, names in lower case.
    Open(String, Vec<(String, String)>),
    /// A closing tag with its name.
    Close(String),
    /// Text, entities decoded.
    Text(String),
    /// The content of a `<script>` or `<style>`: code, kept as written.
    Raw(String),
}

/// Elements that have no closing tag. SVG shapes are written `<path .../>`.
pub const VOID: [&str; 11] = [
    "meta", "link", "rect", "path", "br", "hr", "img", "circle", "line", "polyline", "input",
];

/// Elements whose content is code, not markup.
pub const RAW: [&str; 2] = ["script", "style"];

/// `&amp;` and its four friends turned back into characters.
///
/// # Errors
/// Any other `&` is an error.
pub fn decode(text: &str) -> Result<String, String> {
    const KNOWN: [(&str, char); 5] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&#39;", '\''),
    ];
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some((entity, ch)) = KNOWN.iter().find(|(entity, _)| rest.starts_with(entity)) else {
            return Err(format!(
                "an `&` the reader does not know: {:?}",
                rest.chars().take(20).collect::<String>()
            ));
        };
        out.push(*ch);
        rest = &rest[entity.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Text made safe for element content and for a double-quoted attribute.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// Makes every link to another site open in a new tab, safely: `target="_blank"` and
/// `rel="noopener noreferrer"` are added to each `<a>` whose `href` starts with `https://`.
/// Links inside the site get neither, so they stay in the same tab. Pages are written without
/// these attributes; the generator owns them, so no link can forget them.
#[must_use]
pub fn open_outside_links(html: &str) -> String {
    const REL: &str = " rel=\"noopener noreferrer\"";
    const TARGET: &str = " target=\"_blank\"";
    let mut out = String::with_capacity(html.len() + 256);
    let mut rest = html;
    while let Some(at) = rest.find("<a ") {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let Some(end) = tail.find('>') else { break };
        let tag = &tail[..end];
        if tag.contains(" href=\"https://") {
            out.push_str(&tag.replace(REL, "").replace(TARGET, ""));
            out.push_str(TARGET);
            out.push_str(REL);
        } else {
            out.push_str(tag);
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// The text as a list of tags and text.
///
/// # Errors
/// A tag, attribute, quote, comment or entity the reader does not understand.
pub fn parse(html: &str) -> Result<Vec<Node>, String> {
    let mut nodes = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        if at > 0 {
            nodes.push(Node::Text(decode(&rest[..at])?));
        }
        rest = &rest[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            let end = comment.find("-->").ok_or("a comment without an end")?;
            rest = &comment[end + 3..];
            continue;
        }
        let end = rest.find('>').ok_or_else(|| {
            format!(
                "a tag without an end: {:?}",
                rest.chars().take(40).collect::<String>()
            )
        })?;
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        if tag.eq_ignore_ascii_case("!doctype html") {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            nodes.push(Node::Close(name.trim().to_ascii_lowercase()));
            continue;
        }
        let tag = tag.strip_suffix('/').unwrap_or(tag).trim_end();
        let (name, attributes) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(format!("a tag the reader does not understand: <{tag}>"));
        }
        nodes.push(Node::Open(name.to_owned(), attributes_of(tag, attributes)?));
        if RAW.contains(&name) {
            let close = format!("</{name}>");
            let end = rest
                .find(&close)
                .ok_or_else(|| format!("<{name}> is never closed"))?;
            nodes.push(Node::Raw(rest[..end].to_owned()));
            rest = &rest[end..];
        }
    }
    if !rest.trim().is_empty() {
        nodes.push(Node::Text(decode(rest)?));
    }
    Ok(nodes)
}

fn attributes_of(tag: &str, mut attributes: &str) -> Result<Vec<(String, String)>, String> {
    let mut attrs = Vec::new();
    loop {
        attributes = attributes.trim_start();
        if attributes.is_empty() {
            return Ok(attrs);
        }
        let key_end = attributes
            .find(|c: char| c == '=' || c.is_whitespace())
            .unwrap_or(attributes.len());
        let (key, after) = attributes.split_at(key_end);
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
            return Err(format!(
                "an attribute the reader does not understand in <{tag}>"
            ));
        }
        let key = key.to_ascii_lowercase();
        if let Some(after) = after.strip_prefix("=\"") {
            let (value, after) = after
                .split_once('"')
                .ok_or_else(|| format!("an open quote in <{tag}>"))?;
            attrs.push((key, decode(value)?));
            attributes = after;
        } else {
            if after.starts_with('=') {
                return Err(format!(
                    "an attribute value without double quotes in <{tag}>"
                ));
            }
            attrs.push((key, String::new()));
            attributes = after;
        }
    }
}

/// The value of attribute `key` of an opening tag.
#[must_use]
pub fn attr<'a>(node: &'a Node, key: &str) -> Option<&'a str> {
    match node {
        Node::Open(_, attrs) => attrs
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str()),
        _ => None,
    }
}

/// `node` opens an element called `name`.
#[must_use]
pub fn is_open(node: &Node, name: &str) -> bool {
    matches!(node, Node::Open(tag, _) if tag == name)
}

/// The words a visitor can read: the text of `nodes`, never the code of a script or a style.
#[must_use]
pub fn text_of(nodes: &[Node]) -> String {
    nodes
        .iter()
        .filter_map(|node| match node {
            Node::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// Checks that tags nest: every opening tag (void ones aside) is closed by a tag of the same name,
/// in order.
///
/// # Errors
/// A closing tag with nothing open or of another name, or an element never closed.
pub fn check_balanced(nodes: &[Node]) -> Result<(), String> {
    let mut open: Vec<&str> = Vec::new();
    for node in nodes {
        match node {
            Node::Open(name, _) if !VOID.contains(&name.as_str()) => open.push(name),
            Node::Close(name) => match open.pop() {
                Some(top) if top == name => {}
                Some(top) => return Err(format!("</{name}> closes <{top}>")),
                None => return Err(format!("</{name}> with nothing open")),
            },
            _ => {}
        }
    }
    match open.last() {
        None => Ok(()),
        Some(name) => Err(format!("<{name}> is never closed")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags_attributes_and_text() {
        let nodes = parse("<p class=\"a\" hidden>x &amp; y<br/></p>").unwrap();
        assert_eq!(attr(&nodes[0], "class"), Some("a"));
        assert_eq!(attr(&nodes[0], "hidden"), Some(""));
        assert_eq!(text_of(&nodes), "x & y");
        check_balanced(&nodes).unwrap();
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        assert!(parse("<p>&nbsp;</p>").is_err());
        assert!(parse("<p class=a>x</p>").is_err());
        assert!(parse("<p class=\"a>x</p>").is_err());
        assert!(parse("<!-- open").is_err());
        assert!(check_balanced(&parse("<div><p></div>").unwrap()).is_err());
        assert!(check_balanced(&parse("</p>").unwrap()).is_err());
        assert!(check_balanced(&parse("<div><p></div></p>").unwrap()).is_err());
    }

    #[test]
    fn outside_links_open_in_a_new_tab_and_inside_links_do_not() {
        let page = "<a href=\"https://x.example/a\">out</a> <a class=\"ext\" href=\"https://x.example\" rel=\"noopener noreferrer\">again</a> <a href=\"page.html#a\">in</a> <abbr>no</abbr>";
        let done = open_outside_links(page);
        assert_eq!(
            done,
            "<a href=\"https://x.example/a\" target=\"_blank\" rel=\"noopener noreferrer\">out</a> <a class=\"ext\" href=\"https://x.example\" target=\"_blank\" rel=\"noopener noreferrer\">again</a> <a href=\"page.html#a\">in</a> <abbr>no</abbr>"
        );
        assert_eq!(
            open_outside_links(&done),
            done,
            "running it twice changes nothing"
        );
    }

    #[test]
    fn escape_and_decode_agree() {
        let text = "a < b && \"c\" 'd'";
        assert_eq!(decode(&escape(text)).unwrap(), text);
    }

    #[test]
    fn script_content_is_code() {
        let nodes = parse("<script>if (a < b) { x(); }</script>").unwrap();
        assert!(matches!(&nodes[1], Node::Raw(code) if code.contains("a < b")));
    }
}
