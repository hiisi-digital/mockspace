//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the write guard reads of a round: the phase, by the table the engine reads it by, and a
//! changelist's name, by the grammar the engine parses it with.

use mockspace_lint_rules::changelist_helpers::{
    ChangelistName,
    ClKind,
    ClStatus,
    DeprecationNo,
    Facts,
    ParsedChangelist,
    Phase,
    parse_changelist,
    phase_of,
};

use super::write_guard_phase_tests::{
    git,
    guard_for,
    refused,
    repo_with_rounds,
    run_from,
    write_payload,
};

const ID: &str = "202612010000";

fn name(kind: ClKind, status: ClStatus) -> String {
    ChangelistName::new(ID, kind, status).unwrap().file_name()
}

/// The phase the guard reads in a repository tracking `rounds`: a topic is writable only in
/// TOPIC, and the refusal in every other phase names the phase it read.
fn phase_the_guard_reads(tag: &str, rounds: &[&str]) -> String {
    let repo = repo_with_rounds(tag, rounds);
    let guard = guard_for(&repo);
    let topic = repo.join("mock/design_rounds/202612020000_topic.probe.md");
    let out = run_from(&repo, &guard, &write_payload(&topic));
    if !refused(&out) {
        return Phase::Topic.label().to_string();
    }
    let at = out
        .find("Phase: ")
        .unwrap_or_else(|| panic!("the refusal names no phase: {out}"));
    out[at + "Phase: ".len() ..]
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect()
}

/// The guard's table is the one the engine reads: each of the sixteen combinations of the four
/// facts, tracked as changelists in a repository, reads as the phase the table gives it.
#[test]
fn the_phase_table_and_the_generated_guard_table_agree_over_every_combination() {
    for facts in Facts::ALL {
        let names: Vec<String> = Facts::SINGLES
            .iter()
            .filter(|(fact, ..)| facts.holds(*fact))
            .map(|(_, kind, status)| name(*kind, *status))
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let read = phase_the_guard_reads("agree", &names);
        assert_eq!(
            read,
            phase_of(facts).label(),
            "{facts:?} ({names:?}): the guard and the table disagree"
        );
    }
}

/// After an `unlock`, committed, the write guard reads TOPIC and lets a topic be written, whichever
/// phase the round was unlocked from, and an open src changelist kept in IMPL does not hold the
/// round in another phase.
#[test]
fn the_write_guard_lets_a_topic_be_written_after_unlock() {
    use crate::design_round::{CheckedTree, ReadRound};

    let doc_lock = name(ClKind::Doc, ClStatus::Locked);
    let src = name(ClKind::Src, ClStatus::Active);
    let src_lock = name(ClKind::Src, ClStatus::Locked);
    let rounds: [(&str, Vec<&str>); 3] = [
        ("DRAFT", vec![&doc_lock]),
        ("IMPL", vec![&doc_lock, &src]),
        ("CLOSED", vec![&doc_lock, &src_lock]),
    ];
    for (from, names) in rounds {
        let repo = repo_with_rounds("unlock-topic", &names);
        let guard = guard_for(&repo);
        let topic = repo.join("mock/design_rounds/202612020000_topic.probe.md");
        assert!(
            refused(&run_from(&repo, &guard, &write_payload(&topic))),
            "{from}: a topic is refused before the unlock"
        );

        let rounds_dir = repo.join("mock/design_rounds");
        let cfg = crate::config::Config::from_dir(&repo.join("mock"));
        let tree = CheckedTree::check(&cfg, Phase::Topic).unwrap();
        let landed = match ReadRound::read(&rounds_dir) {
            ReadRound::Draft(round) => round.unlock(&tree),
            ReadRound::Impl(round) => round.unlock(&tree),
            ReadRound::Closed(round) => round.unlock(&tree),
            _ => panic!("{from}: the round was not read in a phase that unlocks"),
        };
        landed.unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &[
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "chore: unlock a round",
        ]);

        let guard = guard_for(&repo);
        let out = run_from(&repo, &guard, &write_payload(&topic));
        assert!(
            !refused(&out),
            "{from}: a topic is written after the unlock: {out}"
        );
    }
}

fn frozen_by_the_guard(repo: &std::path::Path, guard: &str, file: &str) -> Option<&'static str> {
    let path = repo.join("mock/design_rounds").join(file);
    let out = run_from(repo, guard, &write_payload(&path));
    if !refused(&out) {
        None
    } else if out.contains("locked changelist") && out.contains("is FROZEN") {
        Some("locked")
    } else if out.contains("deprecated changelist") && out.contains("is FROZEN") {
        Some("deprecated")
    } else if out.contains("committed and FROZEN") {
        Some("topic")
    } else {
        Some("other")
    }
}

/// A deprecated changelist of any number is as frozen to the guard as the first.
#[test]
fn the_write_guard_treats_a_numbered_deprecated_changelist_as_frozen() {
    let names: Vec<String> = [1, 2, 3, 9, 10, 11, 100]
        .into_iter()
        .flat_map(|n| {
            let status = ClStatus::Deprecated(DeprecationNo::new(n).unwrap());
            [name(ClKind::Doc, status), name(ClKind::Src, status)]
        })
        .collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let repo = repo_with_rounds("frozen-numbered", &refs);
    let guard = guard_for(&repo);
    for file in &names {
        assert_eq!(
            frozen_by_the_guard(&repo, &guard, file),
            Some("deprecated"),
            "{file} was not read as a frozen deprecated changelist"
        );
    }
}

/// The guard's patterns are written from the grammar the parser reads, so a name the parser takes
/// for a locked or a deprecated changelist is one the guard freezes as that, and a name the
/// parser refuses is none the guard calls a changelist.
#[test]
fn the_guards_pattern_and_the_parser_read_every_name_alike() {
    let names = [
        "202612010000_changelist.doc.lock.md",
        "202612010000_changelist.src.lock.md",
        "202612010000_changelist.doc.deprecated.md",
        "202612010000_changelist.src.deprecated.2.md",
        "202612010000_changelist.doc.deprecated.10.md",
        "202612010000_changelist.src.deprecated.123.md",
        "202612010000-kx3f_changelist.doc.deprecated.4.md",
        "202612010000_changelist.doc.deprecated.0.md",
        "202612010000_changelist.doc.deprecated.1.md",
        "202612010000_changelist.doc.deprecated.01.md",
        "202612010000_changelist.doc.deprecated.x.md",
        "202612010000_changelist.doc.deprecated.2.2.md",
        "202612010000_changelist.doc.deprecated..md",
        "202612010000_changelist.doc.lock.2.md",
    ];
    let repo = repo_with_rounds("alike", &names);
    let guard = guard_for(&repo);
    for file in names {
        let expected = match parse_changelist(file).map(|cl: ParsedChangelist| cl.status) {
            Some(ClStatus::Locked) => "locked",
            Some(ClStatus::Deprecated(_)) => "deprecated",
            Some(ClStatus::Active) => unreachable!("{file}"),
            None => "topic",
        };
        assert_eq!(
            frozen_by_the_guard(&repo, &guard, file),
            Some(expected),
            "{file}: the guard and the parser read it differently"
        );
    }
}
