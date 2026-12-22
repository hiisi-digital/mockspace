//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a close says of each flat file it leaves: the command that carries it, or why none does.
//!
//! A topic of the round that nothing ties to it was left flat and named, with one line under the
//! list that held for some of the files and not for others. It was then committed flat, and a flat
//! topic that lands opens a round on the trunk.

use std::path::Path;
use std::process::ExitCode;

use crate::config::Config;
use crate::design_round::*;

const OPTS: SubcmdOpts = SubcmdOpts {
    auto_commit: false,
};

const ROUND: &str = "202610230520";
const LEFT: &str = "202610230519_topic.filed-a-minute-before-the-changelists.md";
const COMMAND: &str = "cargo mock close --take ";

/// A round locked whole, with `extra` flat beside it.
fn locked(extra: &[&str]) -> tempfile::TempDir {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let dr = dir.path().join("design_rounds");
    std::fs::create_dir_all(&dr).unwrap();
    let locks = [
        format!("{ROUND}_changelist.doc.lock.md"),
        format!("{ROUND}_changelist.src.lock.md"),
    ];
    for name in locks
        .iter()
        .map(String::as_str)
        .chain(extra.iter().copied())
    {
        std::fs::write(dr.join(name), "# a changelist: x\n").unwrap();
    }
    dir
}

fn flat(dr: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dr)
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

/// What the close of `round` says of the files that are flat after it.
fn said(dir: &Path, round: &str) -> Option<String> {
    let dr = dir.join("design_rounds");
    leaving(&Config::from_dir(dir), &dr, round, &flat(&dr))
}

/// What the notice says of `name`: the lines from its own to the next that is not indented under it.
fn said_of(notice: &str, name: &str) -> String {
    notice
        .lines()
        .skip_while(|l| l.trim() != name)
        .skip(1)
        .take_while(|l| l.starts_with("    "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_topic_a_close_leaves_is_named_with_the_command_that_carries_it_and_the_command_does() {
    let dir = locked(&[LEFT]);
    let cfg = Config::from_dir(dir.path());
    let dr = dir.path().join("design_rounds");
    assert_eq!(cmd_close(&cfg, &OPTS), ExitCode::SUCCESS);
    assert_eq!(flat(&dr), [LEFT], "the close leaves the topic");

    let notice = said(dir.path(), ROUND).expect("a file was left");
    let line = said_of(&notice, LEFT);
    let (_, taken) = line
        .split_once(COMMAND)
        .unwrap_or_else(|| panic!("no command beside it:\n{notice}"));
    assert_eq!(
        taken.trim(),
        LEFT,
        "the command is whole, with the file in it"
    );

    assert_eq!(
        cmd_close_taking(&cfg, &OPTS, &[taken.trim().to_string()]),
        ExitCode::SUCCESS
    );
    assert!(flat(&dr).is_empty(), "nothing is left flat");
    assert!(
        dr.join(ROUND).join(LEFT).is_file(),
        "and the round holds it"
    );
}

#[test]
fn a_file_the_take_refuses_is_given_the_reason_and_no_command() {
    let later = "209912312359_topic.of-the-next-round.md";
    let dir = locked(&["notes.md", later, LEFT]);
    let cfg = Config::from_dir(dir.path());
    assert_eq!(cmd_close(&cfg, &OPTS), ExitCode::SUCCESS);
    let notice = said(dir.path(), ROUND).unwrap();
    for (name, why) in [("notes.md", "no round id"), (later, "next round")] {
        let line = said_of(&notice, name);
        assert!(line.contains(why), "{name} is not told why:\n{notice}");
        assert!(
            !line.contains(COMMAND),
            "{name} is given a command that refuses it:\n{notice}"
        );
        // the premise: the take does refuse it
        assert_eq!(
            cmd_close_taking(&cfg, &OPTS, &[name.to_string()]),
            ExitCode::FAILURE,
            "{name}"
        );
    }
    assert!(
        said_of(&notice, LEFT).contains(COMMAND),
        "the control:\n{notice}"
    );
}

#[test]
fn a_topic_the_take_would_file_under_another_round_is_told_which() {
    // The take files under the closed round with the greatest id, which this one is not.
    let newer = "202610250000";
    let dir = locked(&[LEFT]);
    let dr = dir.path().join("design_rounds");
    std::fs::create_dir_all(dr.join(newer)).unwrap();
    std::fs::write(
        dr.join(newer).join(".meta"),
        format!("round: {newer}\nclose_at: 202610250100\n"),
    )
    .unwrap();
    let cfg = Config::from_dir(dir.path());
    assert_eq!(cmd_close(&cfg, &OPTS), ExitCode::SUCCESS);
    let notice = said(dir.path(), ROUND).unwrap();
    let line = said_of(&notice, LEFT);
    assert!(line.contains(newer) && !line.contains(COMMAND), "{notice}");
    // the premise
    assert_eq!(
        cmd_close_taking(&cfg, &OPTS, &[LEFT.to_string()]),
        ExitCode::SUCCESS
    );
    assert!(dr.join(newer).join(LEFT).is_file());
}

#[test]
fn a_topic_beside_an_abandoned_round_is_given_no_command_that_files_it_elsewhere() {
    let dir = locked(&[LEFT]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_archive(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    let archived = format!("{ROUND}-abandoned");
    assert!(dr.join(&archived).is_dir());
    let notice = said(dir.path(), &archived).unwrap();
    assert!(!notice.contains(COMMAND), "no round is closed:\n{notice}");
    assert!(
        !said_of(&notice, LEFT).is_empty(),
        "and it is told why:\n{notice}"
    );
}

#[test]
fn a_close_that_leaves_nothing_says_nothing() {
    let dir = locked(&[]);
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(said(dir.path(), ROUND), None);
}

#[test]
fn the_design_round_skill_says_in_one_line_how_a_topic_left_is_carried() {
    let cfg = Config::from_dir(Path::new("/nonexistent-mock-dir"));
    let builtins = crate::render_agent::generate_builtin_templates(
        &cfg,
        &mockspace_lint_rules::LintPack::default(),
    );
    let skill = builtins
        .skills
        .iter()
        .find(|s| s.dir_name == "design-round")
        .expect("the skill");
    assert!(
        skill.body.lines().any(|l| {
            l.contains("cargo mock close")
                && l.contains("--take <file>")
                && l.contains("before the branch lands")
        }),
        "no line names the command and the moment:\n{}",
        skill.body
    );
}
