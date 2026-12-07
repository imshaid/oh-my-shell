//! The helper programs a plan is told about, when they are installed (§13.5).
//!
//! Data only: nothing here looks at the machine. The caller finds which names are on `PATH` and
//! gives them to [`PlanContext::build`](crate::PlanContext::build). A name that is not found is
//! never sent, and the shell looks for no program that is not in this list or in `[ai] tools`.

/// What a helper program is for. The order here is the order in the context line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Open,
    Browser,
    Media,
    Download,
    Viewer,
    Clipboard,
    /// The small tools, and the person's own `[ai] tools`.
    Other,
}

impl Group {
    /// The word before the names in the context line.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Browser => "browser",
            Self::Media => "media",
            Self::Download => "download",
            Self::Viewer => "viewer",
            Self::Clipboard => "clipboard",
            Self::Other => "other",
        }
    }
}

/// A helper program that was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    pub group: Group,
    pub name: String,
}

/// The programs looked for, by the names they have on the common Linux distributions (and under
/// WSL). Omsh is a Linux shell, so there are no macOS names.
pub const HELPERS: &[(Group, &[&str])] = &[
    (Group::Open, &["xdg-open", "gio", "wslview", "open"]),
    (
        Group::Browser,
        &[
            "firefox",
            "firefox-esr",
            "librewolf",
            "google-chrome-stable",
            "google-chrome",
            "chromium",
            "chromium-browser",
            "brave-browser",
            "brave",
            "vivaldi",
            "vivaldi-stable",
            "microsoft-edge",
            "microsoft-edge-stable",
            "opera",
        ],
    ),
    (
        Group::Media,
        &[
            "mpv",
            "vlc",
            "cvlc",
            "ffplay",
            "ffmpeg",
            "celluloid",
            "totem",
            "mplayer",
        ],
    ),
    (
        Group::Download,
        &["yt-dlp", "youtube-dl", "aria2c", "curl", "wget"],
    ),
    (
        Group::Viewer,
        &["feh", "imv", "eog", "loupe", "zathura", "evince", "okular"],
    ),
    (Group::Clipboard, &["wl-copy", "wl-paste", "xclip", "xsel"]),
    (Group::Other, &["notify-send", "jq", "rg", "fd", "fdfind"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_listed_once_and_is_a_plain_command_name() {
        let mut seen: Vec<&str> = Vec::new();
        for (_, names) in HELPERS {
            for name in *names {
                assert!(!seen.contains(name), "{name} twice");
                assert!(
                    name.chars().all(|c| c.is_ascii_graphic() && c != '/'),
                    "{name}"
                );
                seen.push(name);
            }
        }
    }

    #[test]
    fn the_groups_are_in_the_order_of_the_context_line() {
        let groups: Vec<Group> = HELPERS.iter().map(|(group, _)| *group).collect();
        assert!(
            groups.windows(2).all(|pair| pair[0] < pair[1]),
            "{groups:?}"
        );
    }
}
