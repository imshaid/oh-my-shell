//! `omsh-site` is a development tool. It must never reach a release: not the tarball, not the
//! `.deb`, not `install.sh`, not `cargo install`. This holds as long as (1) nothing depends on it,
//! (2) every release command names `-p omsh-cli` and a fixed list of files, and (3) the crate is
//! `publish = false` and takes its version from the workspace (the release tag check reads that).
//! These tests keep all three true. They use `cargo metadata --locked --offline --filter-platform
//! <this machine>`, so they also run in the job with the network off: without the filter cargo
//! wants the manifest of every crate in the lock file, including the ones only other platforms use
//! (`android_system_properties`), and a runner has downloaded only what a Linux build needs.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "helpers of a test file may panic on a broken setup, as the tests themselves do"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    omsh_site::repo_root()
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path))
        .unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

/// The target triple this test runs on, as `rustc -vV` names it.
fn host_triple() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let output = Command::new(rustc)
        .arg("-vV")
        .output()
        .expect("rustc did not start");
    assert!(output.status.success(), "rustc -vV failed");
    String::from_utf8(output.stdout)
        .expect("rustc -vV is not text")
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .expect("rustc -vV names no host")
        .to_owned()
}

fn metadata() -> serde_json::Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args([
            "metadata",
            "--locked",
            "--offline",
            "--filter-platform",
            &host_triple(),
            "--format-version",
            "1",
        ])
        .current_dir(root())
        .output()
        .expect("cargo metadata did not start");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("cargo metadata gave bad JSON")
}

fn id_of(meta: &serde_json::Value, name: &str) -> String {
    meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == name)
        .unwrap_or_else(|| panic!("no package {name}"))["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn nothing_depends_on_omsh_site_and_the_shell_does_not_reach_it() {
    let meta = metadata();
    // No workspace package lists it, whatever the kind of dependency.
    let mut users = Vec::new();
    for package in meta["packages"].as_array().unwrap() {
        let name = package["name"].as_str().unwrap();
        if name == "omsh-site" {
            continue;
        }
        if package["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["name"] == "omsh-site")
        {
            users.push(name.to_owned());
        }
    }
    assert!(
        users.is_empty(),
        "these packages depend on omsh-site: {users:?}"
    );

    // And the dependency tree of the shell (normal, build and development) never gets to it.
    let site = id_of(&meta, "omsh-site");
    let cli = id_of(&meta, "omsh-cli");
    let nodes = meta["resolve"]["nodes"].as_array().unwrap();
    let mut seen = BTreeSet::new();
    let mut stack = vec![cli];
    while let Some(id) = stack.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let node = nodes.iter().find(|n| n["id"] == id.as_str()).unwrap();
        for dep in node["deps"].as_array().unwrap() {
            stack.push(dep["pkg"].as_str().unwrap().to_owned());
        }
    }
    assert!(
        !seen.contains(&site),
        "omsh-site is in the dependency tree of omsh-cli"
    );
    assert!(
        seen.len() > 20,
        "the walk found only {} packages: the check is not looking",
        seen.len()
    );
}

#[test]
fn the_manifest_keeps_it_unpublished_and_out_of_the_workspace_dependencies() {
    let manifest = read("crates/omsh-site/Cargo.toml");
    let lines: Vec<&str> = manifest.lines().map(str::trim).collect();
    assert!(
        lines.contains(&"publish = false"),
        "crates/omsh-site/Cargo.toml must say publish = false"
    );
    assert!(
        lines.contains(&"version.workspace = true"),
        "its version must come from the workspace"
    );
    assert!(
        !read("Cargo.toml").contains("omsh-site"),
        "the root Cargo.toml must not name omsh-site (not even as a workspace dependency)"
    );
}

#[test]
fn every_release_command_builds_the_shell_only() {
    let workflow = read(".github/workflows/release.yml");
    for token in workflow.split_whitespace() {
        assert!(
            token != "--workspace" && token != "--all",
            "release.yml uses {token}"
        );
    }
    let mut checked = 0;
    for line in workflow.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let builds = line.contains("cargo build")
            || line.contains("cargo deb ")
            || (line.contains("cargo install") && !line.contains("cargo install cargo-"));
        if builds {
            assert!(
                line.contains("-p omsh-cli"),
                "this release command does not name -p omsh-cli: {line}"
            );
            checked += 1;
        }
        if line.contains("about.hbs") {
            assert!(
                line.contains("--manifest-path crates/omsh-cli/Cargo.toml"),
                "cargo about must read the omsh-cli manifest: {line}"
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 3,
        "found only {checked} release commands: the check is not looking"
    );
    // `cargo install --git` in the instructions builds one package too.
    for file in ["README.md", "docs/user-guide.md"] {
        for line in read(file)
            .lines()
            .filter(|l| l.contains("cargo install") && l.contains("--git"))
        {
            assert!(
                line.contains("omsh-cli"),
                "{file}: this install command does not name omsh-cli: {line}"
            );
        }
    }
}

#[test]
fn the_deb_and_the_tarball_hold_fixed_lists_of_files() {
    let manifest = read("crates/omsh-cli/Cargo.toml");
    let start = manifest.find("assets = [").expect("no deb assets");
    let block = &manifest[start..];
    let block = &block[..block.find("\n]").unwrap()];
    let sources: Vec<&str> = block
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[\""))
        .filter_map(|line| line.split('"').next())
        .collect();
    assert_eq!(
        sources,
        [
            "target/release/oh-my-shell",
            "../../README.md",
            "../../THIRD-PARTY-LICENSES.html"
        ]
    );

    let script = read("scripts/package-tarball.sh");
    let copies: Vec<&str> = script.lines().filter(|l| l.starts_with("cp ")).collect();
    assert_eq!(
        copies,
        [
            "cp \"$binary\" \"$dir/oh-my-shell\"",
            "cp \"$root/LICENSE\" \"$root/README.md\" \"$root/THIRD-PARTY-LICENSES.html\" \"$dir/\""
        ]
    );
}

#[test]
fn no_release_file_names_the_site_generator() {
    let mut hits = Vec::new();
    let mut files = vec![root().join(".github/workflows/release.yml")];
    for dir in ["scripts", "packaging"] {
        let mut stack = vec![root().join(dir)];
        while let Some(folder) = stack.pop() {
            for entry in fs::read_dir(&folder).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    files.push(path);
                }
            }
        }
    }
    for file in files {
        if let Ok(text) = fs::read_to_string(&file)
            && (text.contains("omsh-site") || text.contains("omsh_site"))
        {
            hits.push(file.display().to_string());
        }
    }
    assert!(
        hits.is_empty(),
        "these release files name omsh-site: {hits:?}"
    );
}
