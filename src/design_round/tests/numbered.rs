//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A round that holds deprecated changelists under numbered names, and one that holds none: what
//! `close` takes, what `rename-round` moves, and the phase either is read in.

use std::path::Path;
use std::process::ExitCode;

use mockspace_lint_rules::changelist_helpers::{
    ClKind,
    ClStatus,
    DeprecationNo,
    Phase,
    current_phase,
    find_changelists,
};

use crate::config::Config;
use crate::design_round::rename::rename_round_on_disk;
use crate::design_round::*;

const OPTS: SubcmdOpts = SubcmdOpts {
    auto_commit: false,
};

const DOC_LOCK: &str = "202610230520_changelist.doc.lock.md";
const SRC_LOCK: &str = "202610230535_changelist.src.lock.md";
const DOC_DEP: &str = "202610230500_changelist.doc.deprecated.md";
const DOC_DEP2: &str = "202610230510_changelist.doc.deprecated.2.md";
const DOC_DEP3: &str = "202610230515_changelist.doc.deprecated.3.md";
const SRC_DEP: &str = "202610230525_changelist.src.deprecated.md";
const SRC_DEP2: &str = "202610230530_changelist.src.deprecated.2.md";
const SRC_DEP12: &str = "202610230531_changelist.src.deprecated.12.md";
const OWN_TOPIC: &str = "202610230520_topic.the-round-answers-this.md";
const PARKED: &str = "202610221816_topic.parked-before-the-round.md";

fn mock(files: &[&str]) -> tempfile::TempDir {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design_rounds")).unwrap();
    for name in files {
        let text = if name.contains("_changelist.") {
            "# a changelist: held\n"
        } else {
            "a topic\n"
        };
        std::fs::write(dir.path().join("design_rounds").join(name), text).unwrap();
    }
    dir
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_type().unwrap().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !n.starts_with(".meta") && !n.starts_with(".history"))
        .collect();
    names.sort();
    names
}

fn sorted(names: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    v.sort();
    v
}

fn phase_of_dir(dr: &Path) -> Phase {
    current_phase(&reading_of(dr).view(), dr)
}

/// A close takes every deprecated changelist of its round, whatever its number, and leaves what
/// is none of the round's flat.
#[test]
fn close_takes_every_numbered_deprecated_changelist() {
    let own = [
        DOC_LOCK, SRC_LOCK, DOC_DEP, DOC_DEP2, DOC_DEP3, SRC_DEP, SRC_DEP2, SRC_DEP12, OWN_TOPIC,
    ];
    let mut files = own.to_vec();
    files.push(PARKED);
    let dir = mock(&files);
    let dr = dir.path().join("design_rounds");
    assert_eq!(phase_of_dir(&dr), Phase::Done);
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&own),
        "the archive holds every deprecated changelist, numbered or not"
    );
    assert_eq!(names_in(&dr), sorted(&[PARKED]));
}

/// The same round under the earlier names alone, no number in any: it reads the phase it read, and
/// closes into the directory it closed into, with the files it took.
#[test]
fn a_round_open_under_the_earlier_names_reads_the_same_phase_and_closes_as_before() {
    let earlier = [DOC_LOCK, SRC_LOCK, DOC_DEP, SRC_DEP, OWN_TOPIC];
    let dir = mock(&earlier);
    let dr = dir.path().join("design_rounds");
    assert_eq!(phase_of_dir(&dr), Phase::Done);
    let cls = find_changelists(&reading_of(&dr).view(), &dr);
    assert_eq!(cls.len(), 4);
    assert!(
        cls.iter()
            .filter(|cl| cl.name().status().is_deprecated())
            .all(|cl| cl.name().status() == ClStatus::FIRST_DEPRECATED)
    );
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(names_in(&dr.join("202610230520")), sorted(&earlier));
    assert_eq!(names_in(&dr), Vec::<String>::new());

    // In flight, the earlier names read as each phase they always did.
    for (files, phase) in [
        (vec![DOC_DEP], Phase::Topic),
        (vec![DOC_DEP, "202610230520_changelist.doc.md"], Phase::Doc),
        (vec![DOC_DEP, DOC_LOCK], Phase::SrcPlan),
        (
            vec![DOC_DEP, DOC_LOCK, SRC_DEP, "202610230535_changelist.src.md"],
            Phase::Src,
        ),
        (vec![DOC_DEP, DOC_LOCK, SRC_DEP, SRC_LOCK], Phase::Done),
    ] {
        let dir = mock(&files);
        assert_eq!(
            phase_of_dir(&dir.path().join("design_rounds")),
            phase,
            "{files:?}"
        );
    }
}

/// `rename-round` moves every deprecated changelist under the new id and keeps its number.
#[test]
fn rename_round_carries_numbered_deprecated_changelists() {
    let id = "202610221529";
    let name = |end: &str| format!("{id}_changelist.{end}");
    let tmp = mock(&[]);
    let dr = tmp.path().join("design_rounds");
    for end in [
        "doc.deprecated.md",
        "doc.deprecated.2.md",
        "doc.deprecated.10.md",
        "src.deprecated.3.md",
        "doc.md",
    ] {
        std::fs::write(dr.join(name(end)), "# a changelist: held\n").unwrap();
    }
    std::fs::write(dr.join(format!("{id}_topic.a.md")), "x\n").unwrap();

    let renamed = rename_round_on_disk(&dr, id, "202610221529-kx3f").unwrap();
    assert_eq!(renamed.new_name, "202610221529-kx3f");
    assert_eq!(names_in(&dr), [
        "202610221529-kx3f_changelist.doc.deprecated.10.md",
        "202610221529-kx3f_changelist.doc.deprecated.2.md",
        "202610221529-kx3f_changelist.doc.deprecated.md",
        "202610221529-kx3f_changelist.doc.md",
        "202610221529-kx3f_changelist.src.deprecated.3.md",
        "202610221529-kx3f_topic.a.md",
    ]);
    let mut deprecated: Vec<(ClKind, ClStatus)> = find_changelists(&reading_of(&dr).view(), &dr)
        .into_iter()
        .filter(|cl| cl.name().status().is_deprecated())
        .map(|cl| (cl.name().kind(), cl.name().status()))
        .collect();
    deprecated.sort_by_key(|(kind, status)| {
        match status {
            ClStatus::Deprecated(no) => (kind.word(), no.get()),
            _ => (kind.word(), 0),
        }
    });
    let numbered = |n| ClStatus::Deprecated(DeprecationNo::new(n).unwrap());
    assert_eq!(deprecated, [
        (ClKind::Doc, numbered(1)),
        (ClKind::Doc, numbered(2)),
        (ClKind::Doc, numbered(10)),
        (ClKind::Src, numbered(3)),
    ]);
}
