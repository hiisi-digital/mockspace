//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mockspace-facts <root> [--config <file>]`: print the facts of the tree under `root`.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use mockspace_facts::{Config, FileRow, RowReader, TableFile, facts};

const USAGE: &str = "usage: mockspace-facts <root> [--config <file>]";

fn main() -> ExitCode {
    let mut root = None;
    let mut config_path = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => {
                match args.next() {
                    Some(p) => config_path = Some(p),
                    None => return usage("`--config` takes a file"),
                }
            },
            flag if flag.starts_with("--") => return usage(&format!("no flag `{flag}`")),
            _ if root.is_none() => root = Some(arg),
            _ => return usage("one root only"),
        }
    }
    let Some(root) = root else { return usage("no root given") };
    let config = match config_path {
        None => Config::default(),
        Some(path) => {
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => return usage(&format!("cannot read the config `{path}`: {e}")),
            };
            match Config::from_text(&text) {
                Ok(c) => c,
                Err(e) => return usage(&format!("the config `{path}` is refused: {e}")),
            }
        },
    };
    let readers: [&dyn RowReader; 2] = [&TableFile, &FileRow];
    let run = facts(Path::new(&root), &config, &readers);
    let mut stdout = std::io::stdout().lock();
    if stdout
        .write_all(run.text().as_bytes())
        .and_then(|()| stdout.flush())
        .is_err()
    {
        return ExitCode::from(2);
    }
    for refusal in &run.refusals {
        eprintln!("refused: {refusal}");
    }
    if run.refusals.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn usage(why: &str) -> ExitCode {
    eprintln!("{why}\n{USAGE}");
    ExitCode::from(2)
}
