//! `omsh-site` writes the documentation site into `docs/`; `omsh-site --check` only compares.

use std::process::ExitCode;

fn main() -> ExitCode {
    let check_only = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--check") => true,
        Some(other) => {
            eprintln!("usage: omsh-site [--check]   (unknown: {other})");
            return ExitCode::from(2);
        }
    };
    let root = omsh_site::repo_root();
    let site = match omsh_site::build(&root) {
        Ok(site) => site,
        Err(problems) => {
            for problem in problems {
                eprintln!("omsh-site: {problem}");
            }
            return ExitCode::FAILURE;
        }
    };
    if check_only {
        let stale = omsh_site::stale(&root, &site);
        for line in &stale {
            eprintln!("omsh-site: {line}");
        }
        if stale.is_empty() {
            println!("docs/ is up to date ({} files)", site.files.len());
            ExitCode::SUCCESS
        } else {
            eprintln!("omsh-site: run `cargo run -p omsh-site` to write the site");
            ExitCode::FAILURE
        }
    } else {
        match omsh_site::write(&root, &site) {
            Ok(()) => {
                println!("wrote {} files into docs/", site.files.len());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("omsh-site: {error}");
                ExitCode::FAILURE
            }
        }
    }
}
