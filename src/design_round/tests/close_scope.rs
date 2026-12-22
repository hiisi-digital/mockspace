//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `close` takes into the round's directory, and what it leaves flat.
//!
//! An active round is the flat files of `design_rounds/`, and a topic filed
//! while the round was in flight, or parked for a later one, sits beside them.
//! A close that moved every flat file filed that topic under the closed round,
//! where it read as finished.

use std::path::Path;
use std::process::ExitCode;

use crate::config::Config;
use crate::design_round::*;

const OPTS: SubcmdOpts = SubcmdOpts {
    auto_commit: false,
};

const DOC_LOCK: &str = "202610230520_changelist.doc.lock.md";
const SRC_LOCK: &str = "202610230535_changelist.src.lock.md";
const OWN_TOPIC: &str = "202610230520_topic.the-round-answers-this.md";
const OWN_SRC_TOPIC: &str = "202610230535_topic.filed-with-the-src-changelist.md";
const PARKED_OLDER: &str = "202610221816_topic.parked-before-the-round.md";
const PARKED_LATER: &str = "202610230600_topic.filed-while-the-round-was-open.md";

fn mock(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design_rounds")).unwrap();
    for (name, text) in files {
        std::fs::write(dir.path().join("design_rounds").join(name), text).unwrap();
    }
    dir
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_type().unwrap().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !n.starts_with(".meta") && !n.starts_with(".history"))
        .collect();
    v.sort();
    v
}

fn sorted(names: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    v.sort();
    v
}

/// What a close says of the files `left`, in a repository where no round is closed.
fn notice_of(left: &[String]) -> Option<String> {
    let dir = mock(&[]);
    leaving(
        &Config::from_dir(dir.path()),
        &dir.path().join("design_rounds"),
        "202610230520",
        left,
    )
}

/// A closable round: both changelists locked and saying something.
fn closable<'a>(extra: &[(&'a str, &'a str)]) -> tempfile::TempDir {
    let mut files: Vec<(&str, &str)> =
        vec![(DOC_LOCK, "# doc changelist: x\n"), (SRC_LOCK, "# src changelist: x\n")];
    files.extend_from_slice(extra);
    mock(&files)
}

#[test]
fn close_moves_its_own_files_and_leaves_an_unrelated_open_topic_flat() {
    let dir =
        closable(&[(OWN_TOPIC, "own\n"), (PARKED_OLDER, "parked\n"), (PARKED_LATER, "later\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, OWN_TOPIC]),
        "the round's own files are what the archive holds"
    );
    assert_eq!(
        names_in(&dr),
        sorted(&[PARKED_OLDER, PARKED_LATER]),
        "a topic of no part of this round stays flat and open"
    );
}

#[test]
fn close_is_a_method_of_the_round_read_in_closed_and_archives_it() {
    let dir = closable(&[(OWN_TOPIC, "own\n"), (PARKED_OLDER, "parked\n")]);
    let dr = dir.path().join("design_rounds");
    let ReadRound::Closed(round) = ReadRound::read(&dr) else {
        panic!("two locked changelists read as CLOSED");
    };
    assert_eq!(
        round.close(&Config::from_dir(dir.path()), &OPTS, &[]),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, OWN_TOPIC]),
        "the method archives the round it was read from"
    );
    assert_eq!(names_in(&dr), sorted(&[PARKED_OLDER]));
}

#[test]
fn a_round_that_is_not_locked_whole_reads_as_no_round_that_can_close() {
    let dir = mock(&[(DOC_LOCK, "# doc changelist: x\n")]);
    let dr = dir.path().join("design_rounds");
    assert!(
        !matches!(ReadRound::read(&dr), ReadRound::Closed(_)),
        "a doc lock alone is DRAFT"
    );
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::FAILURE
    );
    assert_eq!(names_in(&dr), sorted(&[DOC_LOCK]), "nothing moved");
}

#[test]
fn close_takes_the_topic_filed_under_the_src_changelists_own_id() {
    // The two changelists of one round carry different stamps; the topic
    // beside the second one is as much the round's as one beside the first.
    let dir = closable(&[(OWN_SRC_TOPIC, "own\n"), (PARKED_OLDER, "parked\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, OWN_SRC_TOPIC])
    );
    assert_eq!(names_in(&dr), sorted(&[PARKED_OLDER]));
}

#[test]
fn close_takes_a_topic_a_changelist_names_though_its_id_differs() {
    let named = "202610230330_topic.named-by-the-changelist.md";
    let dir = mock(&[
        (
            DOC_LOCK,
            "# doc changelist: x\n\nAnswers `202610230330_topic.named-by-the-changelist.md`.\n",
        ),
        (SRC_LOCK, "# src changelist: x\n"),
        (named, "named\n"),
        (PARKED_OLDER, "parked\n"),
    ]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, named])
    );
    assert_eq!(names_in(&dr), sorted(&[PARKED_OLDER]));
}

#[test]
fn close_takes_a_file_a_changelist_names_though_it_carries_no_round_id() {
    // The help text, the usage guide and the template all say close takes the files one names,
    // with or without an id.
    let named = "notes.md";
    let text = "# doc changelist: x\n\nSee `notes.md`.\n";
    let dir = mock(&[
        (DOC_LOCK, text),
        (SRC_LOCK, "# src changelist: x\n"),
        (named, "notes\n"),
        (PARKED_OLDER, "parked\n"),
    ]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, named])
    );
    assert_eq!(names_in(&dr), sorted(&[PARKED_OLDER]));

    let names = owned(&[DOC_LOCK, SRC_LOCK, named, PARKED_OLDER]);
    let files = files_of_round(&names, |n| {
        Some(if n == DOC_LOCK { text.to_string() } else { String::new() })
    });
    let notice = notice_of(&files.left).expect("the parked topic was left");
    assert!(
        !notice.contains(named),
        "the notice lists a file the round took:\n{notice}"
    );
    assert!(notice.contains(PARKED_OLDER), "{notice}");
}

#[test]
fn close_takes_a_deprecated_changelist_of_its_round() {
    let deprecated = "202610230525_changelist.src.deprecated.md";
    let dir = closable(&[(deprecated, "# src changelist: first try\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, deprecated])
    );
    assert_eq!(names_in(&dr), Vec::<String>::new());
}

#[test]
fn close_leaves_the_readme_and_a_file_without_a_round_id_where_they_are() {
    let dir = closable(&[("README.md", "readme\n"), (".gitkeep", "")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(names_in(&dr), sorted(&[".gitkeep", "README.md"]));
}

#[test]
fn an_abandoned_round_with_changelists_takes_only_its_own_files_like_close() {
    // `archive` runs at any phase. Here the round is in IMPL: the doc changelist is locked and the
    // src one is not, and a topic parked before the round sits beside them. The archive is named
    // by the changelists' id and the parked topic stays flat and open.
    let src_open = "202610230535_changelist.src.md";
    let dir = mock(&[
        (DOC_LOCK, "# doc changelist: x\n"),
        (src_open, "# src changelist: x\n"),
        (OWN_TOPIC, "own\n"),
        (PARKED_OLDER, "parked\n"),
        ("README.md", "r\n"),
    ]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_archive(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520-abandoned")),
        sorted(&[DOC_LOCK, src_open, OWN_TOPIC]),
        "the abandoned round holds its changelists and what they say are its own"
    );
    assert_eq!(
        names_in(&dr),
        sorted(&[PARKED_OLDER, "README.md"]),
        "a topic of no part of the round was swept into its archive"
    );
}

#[test]
fn an_abandoned_round_with_no_changelist_takes_every_flat_file() {
    // The TOPIC phase has no changelists to tell the round's files by, so `archive` takes every
    // flat file and names the archive by the earliest file of any kind. This is the behaviour as
    // it stands, pinned so a change to it is a decision.
    let dir = mock(&[(OWN_TOPIC, "a\n"), (PARKED_OLDER, "b\n"), ("README.md", "r\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_archive(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(names_in(&dr), sorted(&["README.md"]));
    assert_eq!(
        names_in(&dr.join("202610221816-abandoned")),
        sorted(&[OWN_TOPIC, PARKED_OLDER])
    );
}

#[test]
fn a_changelist_naming_a_longer_file_does_not_take_a_shorter_one_inside_its_name() {
    // the changelist names `..named.md.orig`; the file `..named.md` is a different file whose
    // name only occurs inside that one
    let shorter = "202610230330_topic.named.md";
    let longer = "202610230330_topic.named.md.orig";
    let names = owned(&[DOC_LOCK, SRC_LOCK, shorter, longer]);
    let files = files_of_round(&names, |n| {
        Some(if n == DOC_LOCK {
            format!("# doc changelist: x\n\nAnswers `{longer}`.\n")
        } else {
            "# src changelist: x\n".to_string()
        })
    });
    assert_eq!(files.left, owned(&[shorter]));
    assert_eq!(files.taken, owned(&[longer, DOC_LOCK, SRC_LOCK]));
}

#[test]
fn a_changelist_naming_a_file_inside_a_longer_name_before_it_does_not_take_the_shorter() {
    // the character before an occurrence decides it: a name character or `-` continues a longer
    // name, as in `old-<name>`, and a full stop joins one, as in `x.<name>`, so neither names it
    let shorter = "202610230330_topic.named.md";
    let names = owned(&[DOC_LOCK, SRC_LOCK, shorter]);
    let files = files_of_round(&names, |n| {
        Some(if n == DOC_LOCK {
            format!("# doc changelist: x\n\nAnswers `old-{shorter}`.\n")
        } else {
            format!("# src changelist: x\n\nAnswers `x.{shorter}`.\n")
        })
    });
    assert_eq!(files.left, owned(&[shorter]));
    assert_eq!(files.taken, owned(&[DOC_LOCK, SRC_LOCK]));
}

#[test]
fn a_name_character_before_a_file_name_means_the_file_is_not_named() {
    // `a`, `7`, `_`, `-` and `.` before an occurrence each continue a longer name, so none of them
    // names the file; a space, a backtick and an opening bracket do not, and are the controls
    let shorter = "202610230330_topic.named.md";
    for before in ["a", "7", "_", "-", "."] {
        assert_eq!(
            left_of(&format!("Answers {before}{shorter}."), shorter),
            owned(&[shorter]),
            "taken with `{before}` before it"
        );
    }
    for before in [" ", "`", "("] {
        assert!(
            left_of(&format!("Answers {before}{shorter}."), shorter).is_empty(),
            "not taken with `{before}` before it"
        );
    }
}

#[test]
fn a_name_character_after_a_file_name_means_the_file_is_not_named() {
    // `x`, `7`, `_`, `-` and `.x` after an occurrence each continue a longer name; a space, a
    // backtick and a full stop do not, and are the controls
    let shorter = "202610230330_topic.named.md";
    for after in ["x", "7", "_", "-", ".x"] {
        assert_eq!(
            left_of(&format!("Answers {shorter}{after}."), shorter),
            owned(&[shorter]),
            "taken with `{after}` after it"
        );
    }
    for after in [" ", "`", "."] {
        assert!(
            left_of(&format!("Answers {shorter}{after}"), shorter).is_empty(),
            "not taken with `{after}` after it"
        );
    }
}

/// What `files_of_round` leaves flat when the one changelist that names `shorter` says `text`.
fn left_of(text: &str, shorter: &str) -> Vec<String> {
    let names = owned(&[DOC_LOCK, SRC_LOCK, shorter]);
    files_of_round(&names, |n| {
        Some(if n == DOC_LOCK { text.to_string() } else { String::new() })
    })
    .left
}

#[test]
fn a_changelist_naming_a_file_at_the_end_of_a_sentence_still_takes_it() {
    // the control for the whole-name match: a name followed by a full stop, a comma, a bracket or
    // the end of the text is named
    let named = "202610230330_topic.named.md";
    for text in [
        format!("Answers {named}."),
        format!("Answers {named}, and more."),
        format!("Answers ({named})"),
        format!("Answers {named}"),
        format!("{named}\nnext line"),
    ] {
        let names = owned(&[DOC_LOCK, SRC_LOCK, named]);
        let files = files_of_round(&names, |n| {
            Some(if n == DOC_LOCK { text.clone() } else { String::new() })
        });
        assert!(
            files.taken.contains(&named.to_string()),
            "not taken for `{text}`"
        );
    }
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn the_files_close_reports_it_left_are_exactly_the_flat_ones_it_did_not_take_in_name_order() {
    // given in reverse so that a list kept in the order a directory happens to be read in
    // differs from the sorted one
    let names = owned(&[PARKED_LATER, PARKED_OLDER, OWN_TOPIC, SRC_LOCK, DOC_LOCK]);
    let files = files_of_round(&names, |_| Some("# changelist\n".to_string()));
    assert_eq!(files.left, owned(&[PARKED_OLDER, PARKED_LATER]));
    assert_eq!(files.taken, owned(&[DOC_LOCK, OWN_TOPIC, SRC_LOCK]));
}

#[test]
fn the_notice_names_every_file_left_one_to_a_line_and_says_nothing_when_none_is() {
    let notice = notice_of(&owned(&[PARKED_OLDER, PARKED_LATER])).expect("two files were left");
    let lines: Vec<&str> = notice.lines().collect();
    assert!(
        lines.contains(&format!("  {PARKED_OLDER}").as_str()),
        "{notice}"
    );
    assert!(
        lines.contains(&format!("  {PARKED_LATER}").as_str()),
        "{notice}"
    );
    assert!(
        lines.iter().position(|l| l.contains(PARKED_OLDER))
            < lines.iter().position(|l| l.contains(PARKED_LATER)),
        "the files are not listed in the order given:\n{notice}"
    );
    assert_eq!(
        notice_of(&[]),
        None,
        "a close that left nothing has nothing to list"
    );
}

#[test]
fn close_with_tagged_ids_leaves_a_same_minute_round_of_another_tag_flat() {
    // Two rounds opened in the same minute on different branches: same stamp, different tag.
    // Only the files carrying this round's whole id are its own.
    let doc = "202610230520-ab12_changelist.doc.lock.md";
    let src = "202610230520-ab12_changelist.src.lock.md";
    let own = "202610230520-ab12_topic.ours.md";
    let other = "202610230520-cd34_topic.another-branchs.md";
    let dir = mock(&[
        (doc, "# doc changelist: x\n"),
        (src, "# src changelist: x\n"),
        (own, "own\n"),
        (other, "theirs\n"),
    ]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520-ab12")),
        sorted(&[doc, src, own]),
        "the archive is named by the whole id and holds only that id's files"
    );
    assert_eq!(
        names_in(&dr),
        sorted(&[other]),
        "a same-minute topic of another tag was taken"
    );
}

#[test]
fn close_of_an_untagged_round_leaves_a_file_with_a_dash_after_the_minute_flat() {
    // The round's id is the bare minute, so a file reading `<minute>-old_topic.md` carries a
    // suffix that is not a tag and is not this round's whole id: it is another round's, and stays.
    let stray = "202610230520-old_topic.md";
    let dir = closable(&[(stray, "stray\n"), (PARKED_OLDER, "parked\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK]),
        "a file that only shares the round's minute was taken"
    );
    assert_eq!(names_in(&dr), sorted(&[PARKED_OLDER, stray]));
}

// A topic filed a minute before its round's changelists is the round's own, yet nothing in its
// name or any changelist says so, and a locked changelist can no longer be edited to name it. It
// stayed flat, landed on the trunk as a flat file, and put every branch that merged it back in the
// TOPIC phase. `--take` is the close-time way to say it belongs.

const OWN_EARLIER_TOPIC: &str = "202610230519_topic.filed-a-minute-before-the-changelists.md";

#[test]
fn close_takes_a_flat_file_it_is_told_to_take() {
    let dir = closable(&[(OWN_EARLIER_TOPIC, "own\n"), (PARKED_OLDER, "parked\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close_taking(&Config::from_dir(dir.path()), &OPTS, &[
            OWN_EARLIER_TOPIC.to_string()
        ]),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, OWN_EARLIER_TOPIC]),
        "the file named with --take is archived with the round"
    );
    assert_eq!(
        names_in(&dr),
        sorted(&[PARKED_OLDER]),
        "a flat file not named stays where it was"
    );
}

#[test]
fn close_without_take_still_leaves_that_topic_flat() {
    let dir = closable(&[(OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(names_in(&dr), sorted(&[OWN_EARLIER_TOPIC]));
}

#[test]
fn close_refuses_a_take_naming_no_flat_file_and_moves_nothing() {
    let dir = closable(&[(OWN_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close_taking(&Config::from_dir(dir.path()), &OPTS, &[
            "202610230519_topic.typo.md".to_string()
        ]),
        ExitCode::FAILURE,
        "a name that is no flat file is a typo, and a close that went on would leave the file it \
         was meant for flat"
    );
    assert_eq!(
        names_in(&dr),
        sorted(&[DOC_LOCK, SRC_LOCK, OWN_TOPIC]),
        "nothing moved"
    );
}

#[test]
fn close_refuses_a_take_that_is_a_path_and_not_a_flat_file_name() {
    let dir = closable(&[(OWN_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    std::fs::write(dir.path().join("outside.md"), "x\n").unwrap();
    for bad in ["../outside.md", "202610230520/x.md"] {
        assert_eq!(
            cmd_close_taking(&Config::from_dir(dir.path()), &OPTS, &[bad.to_string()]),
            ExitCode::FAILURE,
            "{bad}"
        );
    }
    assert_eq!(names_in(&dr), sorted(&[DOC_LOCK, SRC_LOCK, OWN_TOPIC]));
}

// The close that left a topic flat cannot be run again, since the flat topic makes the phase TOPIC,
// so `--take` with no round open files the topic under the newest closed round.
#[test]
fn take_with_no_round_open_files_a_flat_topic_under_the_newest_closed_round() {
    let dir = closable(&[]);
    let dr = dir.path().join("design_rounds");
    let cfg = Config::from_dir(dir.path());
    assert_eq!(cmd_close(&cfg, &OPTS), ExitCode::SUCCESS);
    std::fs::write(dr.join(OWN_EARLIER_TOPIC), "own\n").unwrap();
    assert_eq!(
        cmd_close_taking(&cfg, &OPTS, &[OWN_EARLIER_TOPIC.to_string()]),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr.join("202610230520")),
        sorted(&[DOC_LOCK, SRC_LOCK, OWN_EARLIER_TOPIC])
    );
    assert!(names_in(&dr).is_empty(), "nothing is left flat");
}

#[test]
fn take_with_no_round_open_and_no_closed_round_moves_nothing() {
    let dir = mock(&[(OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close_taking(&Config::from_dir(dir.path()), &OPTS, &[
            OWN_EARLIER_TOPIC.to_string()
        ]),
        ExitCode::FAILURE
    );
    assert_eq!(names_in(&dr), sorted(&[OWN_EARLIER_TOPIC]));
}

/// A closed round `id` holding one file and a `.meta` that says when and how it closed.
fn closed_round(dr: &Path, id: &str, abandoned: bool, date: &str) {
    let d = dr.join(id);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("a.md"), "kept\n").unwrap();
    std::fs::write(
        d.join(".meta"),
        format!("round: {id}\nclosed: abc\nclose_date: {date}\nabandoned: {abandoned}\n"),
    )
    .unwrap();
}

fn adopt(dir: &tempfile::TempDir, names: &[&str]) -> ExitCode {
    let take: Vec<String> = names.iter().map(|n| (*n).to_string()).collect();
    cmd_close_taking(&Config::from_dir(dir.path()), &OPTS, &take)
}

#[test]
fn the_topic_a_close_left_flat_is_filed_by_the_next_take() {
    // The case the ticket describes: the close leaves the topic flat and says so, and no round is open after it.
    let dir = closable(&[(OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    assert_eq!(
        names_in(&dr),
        sorted(&[OWN_EARLIER_TOPIC]),
        "the close left it flat"
    );
    assert_eq!(adopt(&dir, &[OWN_EARLIER_TOPIC]), ExitCode::SUCCESS);
    assert!(names_in(&dr).is_empty());
}

#[test]
fn the_newest_closed_round_is_the_one_filed_under_and_an_abandoned_one_is_never_it() {
    let dir = mock(&[(OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    closed_round(&dr, "202610210000", false, "2026-10-21");
    closed_round(&dr, "202610230520", false, "2026-10-23");
    closed_round(&dr, "202610240000-abandoned", true, "2026-10-24");
    assert_eq!(adopt(&dir, &[OWN_EARLIER_TOPIC]), ExitCode::SUCCESS);
    assert!(
        dr.join("202610230520").join(OWN_EARLIER_TOPIC).is_file(),
        "the newest closed round took it"
    );
    assert!(!dr.join("202610210000").join(OWN_EARLIER_TOPIC).exists());
    assert!(
        !dr.join("202610240000-abandoned")
            .join(OWN_EARLIER_TOPIC)
            .exists()
    );
}

#[test]
fn a_file_the_closed_round_already_holds_is_never_overwritten() {
    let dir = mock(&[(OWN_EARLIER_TOPIC, "new text\n")]);
    let dr = dir.path().join("design_rounds");
    closed_round(&dr, "202610230520", false, "2026-10-23");
    std::fs::write(
        dr.join("202610230520").join(OWN_EARLIER_TOPIC),
        "frozen text\n",
    )
    .unwrap();
    assert_eq!(adopt(&dir, &[OWN_EARLIER_TOPIC]), ExitCode::FAILURE);
    assert_eq!(
        std::fs::read_to_string(dr.join("202610230520").join(OWN_EARLIER_TOPIC)).unwrap(),
        "frozen text\n"
    );
    assert!(
        dr.join(OWN_EARLIER_TOPIC).is_file(),
        "the flat file is where it was"
    );
}

#[test]
fn a_topic_stamped_after_the_round_closed_is_the_next_rounds_and_stays_flat() {
    let later = "202611050900_topic.the-next-round.md";
    let dir = mock(&[(later, "next\n"), (OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    closed_round(&dr, "202610230520", false, "2026-10-23");
    assert_eq!(adopt(&dir, &[later]), ExitCode::FAILURE);
    assert!(dr.join(later).is_file());
    // the control: the same call for a topic stamped before the close is accepted
    assert_eq!(adopt(&dir, &[OWN_EARLIER_TOPIC]), ExitCode::SUCCESS);
}

#[test]
fn naming_a_file_twice_files_it_once_and_does_not_panic() {
    let dir = mock(&[(OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    closed_round(&dr, "202610230520", false, "2026-10-23");
    assert_eq!(
        adopt(&dir, &[OWN_EARLIER_TOPIC, OWN_EARLIER_TOPIC]),
        ExitCode::SUCCESS
    );
    assert!(dr.join("202610230520").join(OWN_EARLIER_TOPIC).is_file());
}

#[test]
fn a_stray_deprecated_changelist_does_not_stop_the_take() {
    let stray = "202610220000_changelist.doc.deprecated.md";
    let dir = mock(&[(stray, "# old\n"), (OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    closed_round(&dr, "202610230520", false, "2026-10-23");
    assert_eq!(adopt(&dir, &[OWN_EARLIER_TOPIC]), ExitCode::SUCCESS);
}

#[test]
fn a_take_naming_no_flat_file_moves_nothing_when_no_round_is_open() {
    let dir = mock(&[(OWN_EARLIER_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    closed_round(&dr, "202610230520", false, "2026-10-23");
    assert_eq!(
        adopt(&dir, &[OWN_EARLIER_TOPIC, "no-such-file.md"]),
        ExitCode::FAILURE
    );
    assert!(dr.join(OWN_EARLIER_TOPIC).is_file());
}

/// A closed round `round` whose `.meta` records the minute it closed.
fn round_closed_at(dr: &Path, round: &str, close_at: &str) {
    std::fs::create_dir_all(dr.join(round)).unwrap();
    std::fs::write(
        dr.join(round).join(".meta"),
        format!("round: {round}\nclosed: unknown\nclose_date: 2026-10-23\nclose_at: {close_at}\nabandoned: false\n"),
    )
    .unwrap();
}

/// A repository in `dir` with one commit made at a fixed time, and that commit's sha.
fn commit_at_noon(dir: &Path) -> String {
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(dir)
            .env("GIT_COMMITTER_DATE", "2026-10-23T12:00:00+0000")
            .env("GIT_AUTHOR_DATE", "2026-10-23T12:00:00+0000")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    git(&["init", "-q"]);
    std::fs::write(dir.join("f"), "x").unwrap();
    git(&["add", "f"]);
    git(&["commit", "-q", "-m", "close"]);
    git(&["rev-parse", "HEAD"])
}

#[test]
fn a_round_with_no_close_at_is_taken_against_the_minute_of_its_closing_commit() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let dr = dir.path().join("design_rounds");
    std::fs::create_dir_all(&dr).unwrap();
    let sha = commit_at_noon(dir.path());
    let cfg = Config::from_dir(dir.path());
    let stamp = git_commit_stamp(&cfg, &sha).expect("the commit is readable");
    let day = &stamp[.. 8];
    let after = format!("{day}2359_topic.after-the-close.md");
    let before = format!("{day}0000_topic.before-the-close.md");
    std::fs::write(dr.join(&after), "next\n").unwrap();
    std::fs::write(dr.join(&before), "own\n").unwrap();
    let round = "202610230520";
    // a round closed before `close_at` existed: `.meta` holds the sha and the day, and no minute
    std::fs::create_dir_all(dr.join(round)).unwrap();
    std::fs::write(
        dr.join(round).join(".meta"),
        format!("round: {round}\nclosed: {sha}\nclose_date: 2026-10-23\nabandoned: false\n"),
    )
    .unwrap();
    assert_eq!(
        adopt(&dir, &[after.as_str()]),
        ExitCode::FAILURE,
        "after the closing commit's minute is the next round's"
    );
    assert!(dr.join(&after).is_file());
    // the control: a topic stamped before the closing commit is this round's
    assert_eq!(adopt(&dir, &[before.as_str()]), ExitCode::SUCCESS);
    assert!(dr.join(round).join(&before).is_file());
}

#[test]
fn a_topic_is_filed_up_to_the_minute_the_round_closed_and_stays_flat_from_the_next_minute() {
    let dir = mock(&[]);
    let dr = dir.path().join("design_rounds");
    round_closed_at(&dr, "202610230520", "202610231200");
    let before = "202610231159_topic.before-the-close.md";
    let at = "202610231200_topic.at-the-close.md";
    let after = "202610231201_topic.after-the-close.md";
    for name in [before, at, after] {
        std::fs::write(dr.join(name), "t\n").unwrap();
    }
    assert_eq!(
        adopt(&dir, &[after]),
        ExitCode::FAILURE,
        "a minute past the close is the next round's"
    );
    assert!(dr.join(after).is_file());
    // the controls: the minute before and the minute of the close are this round's
    assert_eq!(adopt(&dir, &[before, at]), ExitCode::SUCCESS);
    assert!(dr.join("202610230520").join(before).is_file());
    assert!(dr.join("202610230520").join(at).is_file());
}

#[test]
fn a_flat_file_with_no_round_id_leading_its_name_is_not_taken() {
    let dir = mock(&[("notes.md", "n\n")]);
    let dr = dir.path().join("design_rounds");
    round_closed_at(&dr, "202610230520", "202610231200");
    assert_eq!(adopt(&dir, &["notes.md"]), ExitCode::FAILURE);
    assert!(dr.join("notes.md").is_file());
}

#[test]
fn close_records_the_minute_it_ran_and_a_later_take_reads_it() {
    let dir = closable(&[(OWN_TOPIC, "own\n")]);
    let dr = dir.path().join("design_rounds");
    assert_eq!(
        cmd_close(&Config::from_dir(dir.path()), &OPTS),
        ExitCode::SUCCESS
    );
    let meta = std::fs::read_to_string(dr.join("202610230520").join(".meta")).unwrap();
    let at = meta
        .lines()
        .find_map(|l| l.strip_prefix("close_at: "))
        .expect("close_at is written");
    assert!(valid_minute(at).is_some(), "{at}");
    // a topic stamped far past that minute is the next round's, one far before it is this round's
    let later = "209912312359_topic.far-later.md";
    let earlier = "200001010000_topic.far-earlier.md";
    std::fs::write(dr.join(later), "l\n").unwrap();
    std::fs::write(dr.join(earlier), "e\n").unwrap();
    assert_eq!(adopt(&dir, &[later]), ExitCode::FAILURE);
    assert_eq!(adopt(&dir, &[earlier]), ExitCode::SUCCESS);
}
