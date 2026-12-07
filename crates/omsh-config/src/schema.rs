//! The typed configuration (blueprint §9) and its defaults.
//!
//! The settings are read by the line editor, the history, the safety layer, the AI layer and the
//! rest of the shell. They are defined and checked in this one place, so the first-run file can
//! document all of them and a typo is reported.

use std::collections::BTreeMap;

/// The whole configuration. `Config::default()` is what the shell uses without a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub ui: Ui,
    pub editor: Editor,
    pub prompt: Prompt,
    pub history: History,
    pub safety: Safety,
    pub ai: Ai,
    pub notify: Notify,
    pub update: Update,
}

/// `[ui]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ui {
    /// Name of a theme: a built-in one, or `themes/<name>.toml` in the config directory.
    pub theme: String,
    /// `None` means automatic: reduced over `ssh`, full otherwise (§15.2).
    pub motion: Option<Motion>,
    pub icons: Icons,
    /// How the prompt is laid out (`ui.style`).
    pub style: UiStyle,
    /// When the one-line hint bar is shown at the start of a session (`ui.greeting`).
    pub greeting: Greeting,
    /// What `ls` runs (`ui.ls`).
    pub ls: LsProgram,
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            theme: "nord".to_owned(),
            motion: None,
            icons: Icons::Auto,
            style: UiStyle::Spaced,
            greeting: Greeting::Auto,
            ls: LsProgram::Ls,
        }
    }
}

/// `ui.ls`: which program the word `ls` runs. Oh My Shell does not read the aliases of fish or
/// bash, so a person who has `alias ls=eza` there picks it here, once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LsProgram {
    /// The system `ls` (with the shell's color wrapper).
    Ls,
    /// `eza`, when it is on `PATH`; otherwise `ls` stays as it is.
    Eza,
}

/// `ui.style`: the layout of the prompt. (`blocks` of the UI spec is not built yet.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiStyle {
    /// The prompt of version 1.0: a header line and the symbol line, nothing between commands.
    Plain,
    /// A blank line and a thin rule between commands, and the last status at the right.
    Spaced,
}

/// `ui.greeting`: the hint bar at the top of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Greeting {
    /// The first five sessions after the welcome, then never.
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Full,
    Reduced,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icons {
    Unicode,
    Ascii,
    /// Unicode when the locale is UTF-8 and the terminal is not `dumb`.
    Auto,
}

/// `[editor]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editor {
    pub mode: EditMode,
    /// Fish-style suggestions from history.
    pub hints: bool,
    /// `[editor.abbreviations]`: a word typed and followed by a space becomes its text.
    pub abbreviations: BTreeMap<String, String>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            mode: EditMode::Emacs,
            hints: true,
            abbreviations: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditMode {
    Emacs,
    Vi,
}

/// `[prompt]`: names of segments, in the order they are drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub left: Vec<String>,
    pub right: Vec<String>,
    /// Collapse old prompts to a short one.
    pub transient: bool,
}

impl Default for Prompt {
    fn default() -> Self {
        Self {
            left: strings(&["cwd", "git", "venv"]),
            right: strings(&["status", "duration"]),
            transient: false,
        }
    }
}

/// `[history]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    /// How many commands to keep.
    pub size: u32,
    /// Glob patterns of lines that are not stored. Lines that look like they hold a secret
    /// are never stored, whatever this says (§14.2).
    pub ignore: Vec<String>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            size: 100_000,
            ignore: strings(&[" *"]),
        }
    }
}

/// `[safety]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Safety {
    /// The lowest risk level that asks for confirmation.
    pub confirm: ConfirmLevel,
    pub trash_retention_days: u32,
    /// Limits of the blast-radius walk (§12.3).
    pub blast_radius_max_entries: u32,
    pub blast_radius_max_ms: u32,
}

impl Default for Safety {
    fn default() -> Self {
        Self {
            confirm: ConfirmLevel::Dangerous,
            trash_retention_days: 8,
            blast_radius_max_entries: 50_000,
            blast_radius_max_ms: 300,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmLevel {
    Caution,
    Dangerous,
    Critical,
}

/// `[ai]`. API keys are not here: they live in the keyring (§14.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ai {
    pub enabled: bool,
    /// `None` until the user sets one up: the AI layer stays off (§13.1).
    pub provider: Option<Provider>,
    pub model: Option<String>,
    /// Address of an OpenAI-compatible server (or a non-default Ollama).
    pub base_url: Option<String>,
    /// The size of the model's context window in tokens, when the person says it. Without it
    /// the shell asks the provider where the provider can tell (U4); it wins over what the
    /// provider says.
    pub context_limit: Option<u32>,
    pub context: AiContext,
    /// Helper programs of the person's own, looked for next to the built-in ones when a plan
    /// is asked for (§13.5). Plain command names.
    pub tools: Vec<String>,
    pub inline: AiInline,
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            enabled: true,
            provider: None,
            model: None,
            base_url: None,
            context_limit: None,
            context: AiContext::default(),
            tools: Vec::new(),
            inline: AiInline::default(),
        }
    }
}

/// The names `[ai.inline] fields` accepts: what the line under an AI answer may show (U4).
pub const INLINE_FIELDS: &[&str] = &[
    "model", "effort", "time", "in", "out", "thinking", "cached", "total", "ctx", "speed",
];

/// `[ai.inline]`: the line under each AI answer on a terminal (U4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiInline {
    /// What the line shows, in this order; every name is one of [`INLINE_FIELDS`].
    pub fields: Vec<String>,
    /// A warning appears when the thinking tokens are at least this many times the answer's
    /// tokens. 0 turns the warning off.
    pub thinking_warn: u32,
}

impl Default for AiInline {
    fn default() -> Self {
        Self {
            fields: ["time", "in", "out"].map(str::to_owned).to_vec(),
            thinking_warn: 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Ollama,
    Anthropic,
    OpenAi,
    Gemini,
    OpenAiCompatible,
}

impl Provider {
    /// Every provider, in the order the setup wizard lists them.
    pub const ALL: [Self; 5] = [
        Self::Ollama,
        Self::Anthropic,
        Self::OpenAi,
        Self::Gemini,
        Self::OpenAiCompatible,
    ];

    /// The name used in `config.toml` (`provider = "..."`) and as the name of the key's entry
    /// in the keyring (`oh-my-shell/<name>`, blueprint §9).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ollama => "ollama",
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
            Self::Gemini => "gemini",
            Self::OpenAiCompatible => "openai-compatible",
        }
    }

    /// A name for people: "Anthropic", "OpenAI-compatible server", ...
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama (local)",
            Self::Anthropic => "Anthropic",
            Self::OpenAi => "OpenAI",
            Self::Gemini => "Google Gemini",
            Self::OpenAiCompatible => "OpenAI-compatible server",
        }
    }

    /// Whether this provider needs an API key. Ollama runs locally and has none; a server that
    /// only speaks the OpenAI protocol may or may not ask for one, so it is optional there.
    #[must_use]
    pub const fn key_is_required(self) -> bool {
        matches!(self, Self::Anthropic | Self::OpenAi | Self::Gemini)
    }

    /// Whether the key is used at all (Ollama has none).
    #[must_use]
    pub const fn takes_a_key(self) -> bool {
        !matches!(self, Self::Ollama)
    }
}

/// `[ai.context]`: what may be sent with a request (§13.5). Each item can be turned off.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "one switch for each item of the context"
)]
pub struct AiContext {
    pub os: bool,
    pub cwd: bool,
    pub git: bool,
    pub recent_commands: bool,
    /// Which helper programs are installed. Sent with plans only.
    pub tools: bool,
}

impl Default for AiContext {
    fn default() -> Self {
        Self {
            os: true,
            cwd: true,
            git: true,
            recent_commands: true,
            tools: true,
        }
    }
}

/// `[notify]`: the desktop notification after a long command (§15.3, S28).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notify {
    pub enabled: bool,
    /// A command that ran at least this many seconds notifies.
    pub min_seconds: u32,
    /// Names of programs that never notify: interactive ones, where a long run is a person
    /// working in them. Compared with the program's file name.
    pub ignore: Vec<String>,
}

/// The programs that do not notify by default.
pub const NOTIFY_IGNORE: &[&str] = &[
    "vi",
    "vim",
    "nvim",
    "nano",
    "emacs",
    "micro",
    "hx",
    "less",
    "more",
    "most",
    "man",
    "info",
    "ssh",
    "mosh",
    "top",
    "htop",
    "btop",
    "tmux",
    "screen",
    "watch",
    "sh",
    "bash",
    "zsh",
    "fish",
    "oh-my-shell",
];

impl Default for Notify {
    fn default() -> Self {
        Self {
            enabled: true,
            min_seconds: 10,
            ignore: strings(NOTIFY_IGNORE),
        }
    }
}

/// `[update]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// Look for a new release, at most once a day, on a helper thread after the prompt (S29b).
    /// Off by default: a check is network traffic, and the normal path makes none (Gate C).
    pub check: bool,
    pub channel: Channel,
}

impl Default for Update {
    fn default() -> Self {
        Self {
            check: false,
            channel: Channel::Stable,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Stable,
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

/// The prompt segments the shell knows (§10).
pub const PROMPT_SEGMENTS: &[&str] = &["cwd", "git", "venv", "status", "duration", "time"];

/// The sections and their keys. The loader reports anything else as unknown, and a test checks
/// that the first-run file mentions every key listed here.
pub const SECTIONS: &[(&str, &[&str])] = &[
    (
        "ui",
        &["theme", "motion", "icons", "style", "greeting", "ls"],
    ),
    ("editor", &["mode", "hints", "abbreviations"]),
    ("prompt", &["left", "right", "transient"]),
    ("history", &["size", "ignore"]),
    (
        "safety",
        &[
            "confirm",
            "trash_retention_days",
            "blast_radius_max_entries",
            "blast_radius_max_ms",
        ],
    ),
    (
        "ai",
        &[
            "enabled",
            "provider",
            "model",
            "base_url",
            "context_limit",
            "context",
            "tools",
            "inline",
        ],
    ),
    (
        "ai.context",
        &["os", "cwd", "git", "recent_commands", "tools"],
    ),
    ("ai.inline", &["fields", "thinking_warn"]),
    ("notify", &["enabled", "min_seconds", "ignore"]),
    ("update", &["check", "channel"]),
];
