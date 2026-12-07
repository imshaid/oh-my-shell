//! Parts of the reference pages that are made from the code itself, so they cannot drift from it.
//!
//! A page source asks for one with a line `@gen NAME`. Today there is one: `settings`, the table
//! of every key of `config.toml` from `omsh_config::settings::SETTINGS`, and `changelog`, the
//! versions of `CHANGELOG.md` at the root of the repository.

use omsh_config::Config;
use omsh_config::settings::{Kind, SETTINGS, display};

use crate::html::escape;

/// The HTML a `@gen NAME` line stands for.
///
/// # Errors
/// A name that is not known.
pub fn generate(name: &str) -> Result<String, String> {
    match name {
        "settings" => Ok(settings()),
        "changelog" => {
            let text = std::fs::read_to_string(crate::repo_root().join("CHANGELOG.md"))
                .map_err(|error| format!("@gen changelog: CHANGELOG.md: {error}"))?;
            changelog(&text)
        }
        other => Err(format!("@gen {other}: there is nothing of that name")),
    }
}

/// `text` escaped, with the parts between backticks as code.
fn code_spans(text: &str) -> String {
    text.split('`')
        .enumerate()
        .map(|(index, part)| {
            if index % 2 == 1 {
                format!("<code>{}</code>", escape(part))
            } else {
                escape(part)
            }
        })
        .collect()
}

/// What a key may be set to, in words.
fn values(kind: Kind) -> String {
    match kind {
        Kind::Bool => "<code>true</code> or <code>false</code>".to_owned(),
        Kind::Choice(words) => words
            .iter()
            .map(|word| format!("<code>{}</code>", escape(word)))
            .collect::<Vec<_>>()
            .join(", "),
        Kind::Number => "a number".to_owned(),
        Kind::List => "a list of words".to_owned(),
        Kind::Text => "text".to_owned(),
        Kind::Table => "a table of its own".to_owned(),
    }
}

/// One table for each section of `config.toml`, in the order of the file.
fn settings() -> String {
    let defaults = Config::default();
    let mut out = String::new();
    let mut section = "";
    for setting in SETTINGS {
        let (head, key) = setting.key.split_once('.').unwrap_or(("", setting.key));
        if head != section {
            if !section.is_empty() {
                out.push_str("</tbody></table></div>\n");
            }
            section = head;
            out.push_str(&format!(
                "<h3><code>[{head}]</code></h3>\n<div class=\"tablewrap\"><table>\n<thead><tr><th>Key</th><th>Default</th><th>Values</th><th>What it does</th><th>Settings view</th></tr></thead>\n<tbody>\n"
            ));
        }
        let view = if setting.editable {
            "changes it"
        } else {
            "shows it"
        };
        out.push_str(&format!(
            "<tr><td><code>{}</code></td><td><code>{}</code></td><td>{}</td><td>{}</td><td>{view}</td></tr>\n",
            escape(key),
            escape(&display(&defaults, setting.key)),
            values(setting.kind),
            code_spans(setting.description),
        ));
    }
    out.push_str("</tbody></table></div>\n");
    out
}

/// Code spans and bold words of one line of the changelog; anything else stays plain text.
fn inline(text: &str) -> Result<String, String> {
    if text.contains("](") {
        return Err(format!(
            "a link in the changelog is not supported: {text:?}"
        ));
    }
    let mut out = String::new();
    for (index, part) in text.split('`').enumerate() {
        if index % 2 == 1 {
            out.push_str(&format!("<code>{}</code>", escape(part)));
        } else {
            for (at, bold) in part.split("**").enumerate() {
                if at % 2 == 1 {
                    out.push_str(&format!("<strong>{}</strong>", escape(bold)));
                } else {
                    out.push_str(&escape(bold));
                }
            }
        }
    }
    if text.matches('`').count() % 2 == 1 || text.matches("**").count() % 2 == 1 {
        return Err(format!("an unclosed ` or ** in the changelog: {text:?}"));
    }
    Ok(out)
}

/// The versions of `CHANGELOG.md` as HTML: a `<h2>` for each version, a bold line for each
/// `###` part, paragraphs and bullet lists. What comes before the first `## ` line is left out.
fn changelog(text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut item: Option<Vec<&str>> = None;
    let mut in_list = false;
    let mut started = false;
    // What is not released yet stays in the file and off the site.
    let mut unreleased = false;

    let flush_paragraph = |paragraph: &mut Vec<&str>, out: &mut String| -> Result<(), String> {
        if !paragraph.is_empty() {
            out.push_str(&format!("<p>{}</p>\n", inline(&paragraph.join(" "))?));
            paragraph.clear();
        }
        Ok(())
    };
    let flush_item = |item: &mut Option<Vec<&str>>, out: &mut String| -> Result<(), String> {
        if let Some(lines) = item.take() {
            out.push_str(&format!("<li>{}</li>\n", inline(&lines.join(" "))?));
        }
        Ok(())
    };

    for line in text.lines() {
        if line.starts_with("## ") {
            unreleased = line.trim_end() == "## Unreleased";
        }
        if unreleased {
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            flush_paragraph(&mut paragraph, &mut out)?;
            flush_item(&mut item, &mut out)?;
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            started = true;
            out.push_str(&format!("<h2>Version {}</h2>\n", inline(heading)?));
        } else if !started {
            continue;
        } else if let Some(heading) = line.strip_prefix("### ") {
            flush_paragraph(&mut paragraph, &mut out)?;
            flush_item(&mut item, &mut out)?;
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            out.push_str(&format!("<p><strong>{}</strong></p>\n", inline(heading)?));
        } else if let Some(first) = line.strip_prefix("- ") {
            flush_paragraph(&mut paragraph, &mut out)?;
            flush_item(&mut item, &mut out)?;
            if !in_list {
                out.push_str("<ul>\n");
                in_list = true;
            }
            item = Some(vec![first]);
        } else if line.trim().is_empty() {
            flush_paragraph(&mut paragraph, &mut out)?;
            flush_item(&mut item, &mut out)?;
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
        } else if line.starts_with("  ") {
            match item.as_mut() {
                Some(lines) => lines.push(line.trim()),
                None => return Err(format!("an indented line outside a bullet: {line:?}")),
            }
        } else {
            paragraph.push(line.trim());
        }
    }
    flush_paragraph(&mut paragraph, &mut out)?;
    flush_item(&mut item, &mut out)?;
    if in_list {
        out.push_str("</ul>\n");
    }
    if out.is_empty() {
        return Err("CHANGELOG.md has no `## ` version".to_owned());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changelog_becomes_versions_bullets_and_paragraphs() {
        let html = changelog(
            "# Changelog\n\nIntro [x](y)\n\n## 1.0.0 (2026-01-01)\n\nText with `code`.\n\n### Part\n\n- **Bold** one\n  goes on.\n- Two <b>\n\n## 0.1.0 (2025-01-01)\n\nOld.\n",
        )
        .unwrap();
        assert_eq!(
            html,
            "<h2>Version 1.0.0 (2026-01-01)</h2>\n<p>Text with <code>code</code>.</p>\n<p><strong>Part</strong></p>\n<ul>\n<li><strong>Bold</strong> one goes on.</li>\n<li>Two &lt;b&gt;</li>\n</ul>\n<h2>Version 0.1.0 (2025-01-01)</h2>\n<p>Old.</p>\n"
        );
    }

    #[test]
    fn what_is_not_released_is_left_out() {
        let html = changelog("## Unreleased\n\n- soon\n\n## 1.0.0\n\nOut.\n").unwrap();
        assert_eq!(html, "<h2>Version 1.0.0</h2>\n<p>Out.</p>\n");
    }

    #[test]
    fn what_the_converter_cannot_do_is_refused() {
        assert!(changelog("## 1\n\n- see [a](b)\n").is_err());
        assert!(changelog("## 1\n\n  stray\n").is_err());
        assert!(changelog("## 1\n\n- `open\n").is_err());
        assert!(changelog("nothing\n").is_err());
    }

    #[test]
    fn the_real_changelog_converts_and_has_every_version() {
        let html = generate("changelog").unwrap();
        for version in [
            "1.2.0", "1.1.3", "1.1.2", "1.1.1", "1.1.0", "1.0.0", "0.1.1", "0.1.0",
        ] {
            assert!(
                html.contains(&format!("<h2>Version {version} (")),
                "{version}"
            );
        }
    }

    #[test]
    fn every_setting_has_a_row_and_the_tables_are_balanced() {
        let html = settings();
        for setting in SETTINGS {
            let key = setting.key.split_once('.').unwrap().1;
            assert!(html.contains(&format!("<td><code>{}</code></td>", escape(key))));
        }
        assert_eq!(
            html.matches("<table>").count(),
            html.matches("</table>").count()
        );
        assert!(html.contains("<h3><code>[ai]</code></h3>"));
    }

    #[test]
    fn backticks_in_a_description_become_code() {
        assert_eq!(
            code_spans("What `ls` runs <x>."),
            "What <code>ls</code> runs &lt;x&gt;."
        );
    }

    #[test]
    fn an_unknown_name_is_refused() {
        assert!(generate("nope").is_err());
    }
}
