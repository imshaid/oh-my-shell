//! Facts on the Safety and AI pages that the code can be asked about: the rule table, the
//! defaults, the providers, the commands and the key formats. A page that says something the code
//! no longer does fails here.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "helpers of a test file may panic on a broken setup, as the tests themselves do"
)]

use std::fs;

use omsh_config::settings::rows;
use omsh_config::{Config, Provider};
use omsh_safety::RULES;
use omsh_site::{check, facts, repo_root};

/// The text of a finished page: tags removed, character references undone, white space folded.
fn text_of(page: &str) -> String {
    let html = fs::read_to_string(repo_root().join("docs").join(page)).unwrap();
    let mut out = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let out = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn source(path: &str) -> String {
    fs::read_to_string(repo_root().join(path)).unwrap()
}

#[test]
fn the_rule_table_on_the_risk_page_is_the_rule_table_of_the_code() {
    let page = text_of("risk-levels.html");
    assert!(
        page.contains(&format!("There are {} rules.", RULES.len())),
        "the page does not state {} rules",
        RULES.len()
    );
    for rule in RULES {
        let row = format!(
            "{} {} {}",
            rule.id,
            rule.level.name(),
            rule.reason.split_whitespace().collect::<Vec<_>>().join(" ")
        );
        assert!(page.contains(&row), "no row for {}: {row}", rule.id);
    }
}

#[test]
fn the_safety_defaults_on_the_pages_are_the_defaults_of_the_config() {
    let config = Config::default();
    let blast = text_of("blast-radius.html");
    assert!(blast.contains(&format!(
        "{} entries (default {})",
        "blast_radius_max_entries",
        group(config.safety.blast_radius_max_entries)
    )));
    assert!(blast.contains(&format!(
        "blast_radius_max_ms milliseconds (default {})",
        config.safety.blast_radius_max_ms
    )));
    assert!(blast.contains(&format!(
        "blast_radius_max_entries = {}",
        config.safety.blast_radius_max_entries
    )));
    let trash = text_of("trash-and-undo.html");
    assert!(trash.contains(&format!(
        "Files stay for {} days by default",
        config.safety.trash_retention_days
    )));
    assert!(text_of("risk-levels.html").contains("dangerous (the default)"));
    assert_eq!(config.safety.confirm, omsh_config::ConfirmLevel::Dangerous);
}

/// 50000 as "50,000".
fn group(number: u32) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (at, ch) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[test]
fn the_setup_page_names_every_provider_its_address_and_every_ai_command() {
    let page = text_of("setup.html");
    for provider in Provider::ALL {
        let label = provider.label().replace(" (local)", "");
        assert!(page.contains(&label), "{label} is not on the setup page");
    }
    let providers = source("crates/omsh-ai/src/genai_provider.rs");
    for address in [
        "https://api.anthropic.com/v1",
        "https://api.openai.com/v1",
        "https://generativelanguage.googleapis.com/v1beta",
        "http://localhost:11434",
    ] {
        assert!(providers.contains(address), "{address} left the code");
        assert!(page.contains(address), "{address} is not on the setup page");
    }
    // `AI_COMMANDS` lists the words after `omsh ai`; the page has a row for each.
    let commands = source("crates/omsh-cli/src/ai/mod.rs");
    let list = commands
        .split("AI_COMMANDS: &[&str] = &[")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .unwrap();
    let words: Vec<&str> = list
        .split(',')
        .map(|word| word.trim().trim_matches('"'))
        .filter(|word| !word.is_empty())
        .collect();
    assert!(words.len() >= 5, "{words:?}");
    for word in words {
        assert!(
            page.contains(&format!("omsh ai {word}")),
            "omsh ai {word} is not on the setup page"
        );
    }
}

#[test]
fn the_path_advice_on_the_pages_is_what_the_installer_prints() {
    let installer = source("scripts/install.sh");
    for needle in [
        "is not in your PATH",
        "command not found",
        "fish_add_path $pf_tilde",
        r#"export PATH=\"$pf_var:\$PATH\""#,
        "open a new terminal",
        "Until then, start it with:",
        "does not edit any startup file",
    ] {
        assert!(installer.contains(needle), "{needle:?} left the installer");
    }
    let quick = text_of("quick-start.html");
    for needle in [
        "If omsh says command not found",
        r#"export PATH="$HOME/.local/bin:$PATH""#,
        "fish_add_path ~/.local/bin",
        "~/.local/bin/oh-my-shell",
        "open now",
        "never edits your shell's startup files",
    ] {
        assert!(
            quick.contains(needle),
            "{needle:?} is not on the quick start"
        );
    }
    // The other pages send the reader to that section.
    for page in ["install.html", "troubleshooting-and-faq.html"] {
        let html = fs::read_to_string(repo_root().join("docs").join(page)).unwrap();
        assert!(
            html.contains("quick-start.html#if-omsh-says-command-not-found"),
            "{page} does not link to the fix"
        );
    }
}

#[test]
fn the_wizard_still_asks_what_the_setup_page_says_it_asks() {
    let wizard = source("crates/omsh-cli/src/ai/setup.rs");
    for needle in [
        "Press Ctrl+C at any question to stop; nothing is saved then.",
        "(what you type is hidden)",
        "Continue without a key?",
        "Save the settings anyway?",
        "giving up after 3 tries",
        "Esc lets you type a name that is not in the list.",
    ] {
        assert!(wizard.contains(needle), "{needle:?} left the wizard");
    }
    let page = text_of("setup.html");
    for needle in [
        "Press Ctrl+C at any question to stop, and nothing is saved.",
        "Continue without a key?",
        "Save the settings anyway?",
    ] {
        assert!(page.contains(needle), "{needle:?} is not on the setup page");
    }
    // The key goes to the keyring or the file, never to `config.toml`.
    let keys = source("crates/omsh-ai/src/keys.rs");
    assert!(keys.contains("oh-my-shell/<provider>"));
    assert!(keys.contains("mode(0o600)") && keys.contains("mode(0o700)"));
    assert!(page.contains("credentials"));
}

#[test]
fn the_context_switches_are_listed_with_their_defaults() {
    let page = text_of("what-is-sent.html");
    let config = Config::default();
    for row in rows(&config, None)
        .iter()
        .filter(|row| row.setting.key.starts_with("ai.context."))
    {
        assert_eq!(row.running, "true", "{}", row.setting.key);
        assert!(
            page.contains(&format!("{} true", row.setting.key)),
            "{} with its default is not on the page",
            row.setting.key
        );
        assert!(row.setting.editable, "{}", row.setting.key);
    }
}

#[test]
fn every_helper_program_that_is_looked_for_is_on_the_page() {
    let page = text_of("what-is-sent.html");
    for (group, names) in omsh_ai::HELPERS {
        // Each name is in `<code>`, and the page reader makes a space of every tag.
        let listed = names.join(" , ");
        assert!(page.contains(&listed), "{}: {listed}", group.label());
    }
}

#[test]
fn the_sizes_on_the_pages_are_the_sizes_in_the_code() {
    let explain = source("crates/omsh-ai/src/explain.rs");
    assert!(explain.contains("OUTPUT_HEAD_CHARS: usize = 2_000"));
    assert!(explain.contains("OUTPUT_TAIL_CHARS: usize = 6_000"));
    assert!(explain.contains("EXPLAIN_MAX_TOKENS: u32 = 1024"));
    let prompt = source("crates/omsh-ai/src/prompt.rs");
    assert!(prompt.contains("PLAN_MAX_TOKENS: u32 = 2048"));
    let context = source("crates/omsh-ai/src/context.rs");
    assert!(context.contains("RECENT_COMMANDS: usize = 3"));
    assert!(context.contains("COMMAND_LINES: usize = 3"));
    assert!(context.contains("LINE_CHARS: usize = 200"));
    assert!(context.contains("NAME_CHARS: usize = 300"));
    let history = source("crates/omsh-ai/src/history_search.rs");
    assert!(history.contains("REQUEST_CHARS: usize = 1_000"));
    assert!(history.contains("DEFAULT_NEWEST: u32 = 20"));
    assert!(history.contains("MAX_NEWEST: u32 = 100"));
    assert!(source("crates/omsh-ai/src/plan.rs").contains("MAX_STEPS: usize = 8"));
    assert!(source("crates/omsh-ai/src/conversation.rs").contains("SOFT_TURN_LIMIT: usize = 5"));

    let sent = text_of("what-is-sent.html");
    for words in [
        "at most 3 lines of 200 characters",
        "Your last 3 commands",
        "cut at 300 characters",
        "first 2,000 and the last 6,000 characters",
        "at most 1,000 characters",
    ] {
        assert!(sent.contains(words), "{words:?} is not on What is sent");
    }
    assert!(text_of("asking.html").contains("1,024 tokens for an explanation, 2,048 for a plan"));
    assert!(text_of("asking.html").contains("20 commands unless it asks for more, at most 100"));
    assert!(text_of("plans.html").contains("After five turns"));
    assert!(text_of("overview.html").contains("up to 8 steps"));
}

#[test]
fn the_secret_page_names_every_key_format_of_the_rules() {
    let rules = source("crates/omsh-secrets/src/lib.rs");
    let page = text_of("secrets-and-privacy.html");
    let mut found = 0;
    for part in rules.split("prefix: b\"").skip(1) {
        let prefix = part.split('"').next().unwrap();
        // `AKIA` and `ASIA` are shown as `AKIA…`, and `sk-` and `AIza` the same way.
        assert!(page.contains(prefix), "{prefix} is not on the secrets page");
        found += 1;
    }
    assert_eq!(found, 10, "the table of key formats changed");
    for suffix in ["_KEY", "_TOKEN", "_SECRET"] {
        assert!(page.contains(suffix));
    }
}

#[test]
fn links_to_other_sites_are_listed_and_open_without_a_referrer() {
    let mut used = std::collections::BTreeSet::new();
    let repo = facts().repo;
    for entry in fs::read_dir(repo_root().join("docs")).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".html") {
            continue;
        }
        let html = fs::read_to_string(entry.path()).unwrap();
        for tag in html.split("<a ").skip(1) {
            let tag = tag.split('>').next().unwrap();
            let Some(href) = tag
                .split("href=\"")
                .nth(1)
                .and_then(|r| r.split('"').next())
            else {
                continue;
            };
            let Some(rest) = href.strip_prefix("https://") else {
                continue;
            };
            if href == repo || href.starts_with(&format!("{repo}/")) {
                continue;
            }
            let host = rest.split('/').next().unwrap();
            assert!(
                check::LINKED_HOSTS.contains(&host),
                "{name}: {href} is not a listed host"
            );
            assert!(
                tag.contains("rel=\"noopener noreferrer\""),
                "{name}: {href} has no rel=\"noopener noreferrer\""
            );
            used.insert(host.to_owned());
        }
    }
    for host in check::LINKED_HOSTS {
        assert!(used.contains(host), "{host} is listed and no page links it");
    }
}

// -- the Reference and Help pages ------------------------------------------------------------

/// The raw HTML of a finished page.
fn raw(page: &str) -> String {
    fs::read_to_string(repo_root().join("docs").join(page)).unwrap()
}

/// The words in `<code>` inside the first cell of every table row of a page.
fn first_cell_words(page: &str) -> Vec<String> {
    let html = raw(page);
    let mut words = Vec::new();
    for row in html.split("<tr><td>").skip(1) {
        let cell = row.split("</td>").next().unwrap();
        for part in cell.split("<code>").skip(1) {
            words.push(part.split("</code>").next().unwrap().replace("&amp;", "&"));
        }
    }
    words
}

/// The names of the `### ` headings of `docs/commands.md` between two `## ` headings, without
/// the backticks.
fn headings_between(start: &str, end: &str) -> Vec<String> {
    let text = source("docs/commands.md");
    let from = text.find(start).unwrap();
    let to = from + text[from..].find(end).unwrap();
    text[from..to]
        .lines()
        .filter_map(|line| line.strip_prefix("### "))
        .map(|name| name.replace('`', ""))
        .collect()
}

#[test]
fn the_builtins_page_lists_every_builtin_of_the_shell_and_only_those() {
    let words = first_cell_words("builtins.html");
    for name in omsh_exec::builtin_names() {
        assert!(
            words.iter().any(|word| word == name),
            "the Builtins page has no row for {name}"
        );
    }
    for word in &words {
        assert!(
            omsh_exec::builtin_names().contains(&word.as_str()),
            "the Builtins page lists {word}, which the shell does not have as a builtin"
        );
    }
}

#[test]
fn the_omsh_commands_page_lists_the_commands_of_the_audited_reference() {
    let wanted = headings_between("## omsh commands", "## Environment variables");
    assert!(wanted.len() >= 10, "{wanted:?}");
    let have: Vec<String> = first_cell_words("omsh-commands.html");
    assert_eq!(have, wanted);
}

#[test]
fn the_keys_page_has_the_sections_of_the_audited_reference() {
    let wanted = headings_between("## Keys", "## Settings (`config.toml`)");
    let page = text_of("keys.html");
    for name in &wanted {
        assert!(page.contains(name.split(" (").next().unwrap()), "{name}");
    }
    assert_eq!(raw("keys.html").matches("<h2 id=").count(), wanted.len());
}

#[test]
fn the_configuration_page_has_a_row_for_every_setting_and_the_right_switches() {
    let html = raw("configuration.html");
    let all = omsh_config::settings::SETTINGS;
    assert_eq!(
        html.matches("<td>shows it</td>").count(),
        all.iter().filter(|s| !s.editable).count()
    );
    assert_eq!(
        html.matches("<td>changes it</td>").count(),
        all.iter().filter(|s| s.editable).count()
    );
    let config = Config::default();
    for setting in all {
        let key = setting.key.split_once('.').unwrap().1;
        assert!(
            html.contains(&format!("<td><code>{key}</code></td>")),
            "{}",
            setting.key
        );
        let default = omsh_config::settings::display(&config, setting.key);
        assert!(
            html.contains(&format!("<code>{}</code>", default.replace('&', "&amp;"))),
            "{}",
            setting.key
        );
    }
}

#[test]
fn the_newest_release_on_the_whats_new_page_is_the_version_of_the_workspace() {
    let page = raw("whats-new.html");
    let first = page.split("<h2 id=\"version-").nth(1).unwrap();
    assert!(
        first.starts_with(&facts().version.replace('.', "-")),
        "the first version on the page is not {}: {}",
        facts().version,
        &first[..30]
    );
}
