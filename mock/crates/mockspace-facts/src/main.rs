//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mockspace-facts <root> [--config <file>]`: print the facts of the tree under `root`.
//! `mockspace-facts --diff <before> <after>`: print how two files of facts differ.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use mockspace_facts::{Config, Described, FileRow, RowReader, TableFile, difference, facts};

const USAGE: &str = "usage: mockspace-facts <root> [--config <file>]\n       mockspace-facts --diff <before> <after>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--diff") {
        return diff(&args[1 ..]);
    }
    let mut root = None;
    let mut config_path = None;
    let mut args = args.into_iter();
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
    let shape = match config_path {
        None => Described::Today(Config::default()),
        Some(path) => {
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => return usage(&format!("cannot read the config `{path}`: {e}")),
            };
            match Described::from_text(&text) {
                Ok(c) => c,
                Err(e) => return usage(&format!("the config `{path}` is refused: {e}")),
            }
        },
    };
    let readers: [&dyn RowReader; 2] = [&TableFile, &FileRow];
    let run = facts(Path::new(&root), &shape, &readers);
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

/// Print how the facts in the file `before` differ from those in `after`: exit 0 where they do not,
/// 1 where they do, 2 where a file cannot be read or holds a line that is no fact.
fn diff(files: &[String]) -> ExitCode {
    let [before, after] = files else {
        return usage("`--diff` takes two files of facts");
    };
    let read = |path: &String| {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read `{path}`: {e}"))
    };
    let (before, after) = match (read(before), read(after)) {
        (Ok(b), Ok(a)) => (b, a),
        (Err(e), _) | (_, Err(e)) => return usage(&e),
    };
    let difference = match difference(&before, &after) {
        Ok(d) => d,
        Err(e) => return usage(&format!("not facts, {e}")),
    };
    let mut stdout = std::io::stdout().lock();
    if stdout
        .write_all(difference.text().as_bytes())
        .and_then(|()| stdout.flush())
        .is_err()
    {
        return ExitCode::from(2);
    }
    if difference.differs() { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn usage(why: &str) -> ExitCode {
    eprintln!("{why}\n{USAGE}");
    ExitCode::from(2)
}
