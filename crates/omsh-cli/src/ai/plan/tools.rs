//! Which helper programs are installed, for the context of a plan (§13.5).
//!
//! Only the names of [`omsh_ai::HELPERS`] and of `[ai] tools` are looked up, in the `PATH` of
//! this shell. Nothing is started, nothing is remembered and nothing goes to the network. This
//! runs only after a `?` request, never on the normal command path.

use omsh_ai::{Group, HELPERS, Tool};
use omsh_exec::Shell;

/// The listed programs and `extras` that this shell would find, in the order of the list.
pub(super) fn installed(shell: &Shell, extras: &[String]) -> Vec<Tool> {
    let listed = HELPERS
        .iter()
        .flat_map(|(group, names)| names.iter().map(move |name| (*group, *name)));
    let own = extras.iter().map(|name| (Group::Other, name.as_str()));
    listed
        .chain(own)
        .filter(|(_, name)| usable(shell, name))
        .map(|(group, name)| Tool {
            group,
            name: name.to_owned(),
        })
        .collect()
}

fn usable(shell: &Shell, name: &str) -> bool {
    let Some(path) = shell.program_path(name) else {
        return false;
    };
    // `open` has also been a name for `openvt`, which starts a program on another virtual
    // console: not something to open a file or an address with.
    if name == "open" {
        let real = std::fs::canonicalize(&path).unwrap_or(path);
        return real.file_name().is_none_or(|file| file != "openvt");
    }
    true
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use omsh_exec::Io;

    use super::*;

    struct Bin(PathBuf);

    impl Bin {
        fn new() -> Self {
            static COUNT: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!(
                "omsh-tools-{}-{}",
                std::process::id(),
                COUNT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn add(&self, name: &str, mode: u32) {
            let path = self.0.join(name);
            fs::write(&path, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        }

        /// A shell whose whole `PATH` is this folder.
        fn shell(&self) -> Shell {
            let mut shell = Shell::new();
            let mut files = Io::process();
            shell.run_source(&format!("PATH='{}'", self.0.display()), true, &mut files);
            shell
        }
    }

    impl Drop for Bin {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn names(found: &[Tool]) -> Vec<(Group, &str)> {
        found.iter().map(|t| (t.group, t.name.as_str())).collect()
    }

    #[test]
    fn only_what_can_be_run_is_found_in_the_order_of_the_list() {
        let bin = Bin::new();
        for name in ["mpv", "xdg-open", "firefox", "mine", "unlisted"] {
            bin.add(name, 0o755);
        }
        // A file that cannot be run, and a folder with a listed name.
        bin.add("vlc", 0o644);
        fs::create_dir(bin.0.join("curl")).unwrap();
        let extras = ["mine".to_owned(), "not-there".to_owned()];
        assert_eq!(
            names(&installed(&bin.shell(), &extras)),
            [
                (Group::Open, "xdg-open"),
                (Group::Browser, "firefox"),
                (Group::Media, "mpv"),
                (Group::Other, "mine"),
            ]
        );
    }

    #[test]
    fn open_is_left_out_when_it_is_openvt() {
        let bin = Bin::new();
        bin.add("openvt", 0o755);
        symlink(Path::new("openvt"), bin.0.join("open")).unwrap();
        assert_eq!(names(&installed(&bin.shell(), &[])), []);
        // Not even through the person's own list.
        assert_eq!(names(&installed(&bin.shell(), &["open".to_owned()])), []);

        let other = Bin::new();
        other.add("xdg-open", 0o755);
        symlink(Path::new("xdg-open"), other.0.join("open")).unwrap();
        assert_eq!(
            names(&installed(&other.shell(), &[])),
            [(Group::Open, "xdg-open"), (Group::Open, "open")]
        );
    }
}
