//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::ffi::OsStr;

use super::*;

/// The ordinary case, and the one the whole change is for.
#[test]
fn nothing_in_the_way_means_the_roots_share_one_directory() {
    assert!(may_share(&[], None));
    assert!(may_share(&["--nocapture"], None));
}

/// Deleting this check leaves a machine that already shares one build
/// directory with two of them, which is the duplication this exists to
/// remove, arrived at from the other side.
#[test]
fn an_inherited_target_dir_is_left_alone() {
    assert!(!may_share(&[], Some(OsStr::new("/somewhere/shared"))));
    assert!(!may_share(&["--nocapture"], Some(OsStr::new("/elsewhere"))));
}

/// Set but empty is read as set. Cargo's own handling of an empty value is
/// not something this can observe, and declining to pass a flag is the
/// reading that cannot break anything: the worst it costs is the
/// duplication that was there before.
#[test]
fn an_empty_inherited_value_still_counts_as_set() {
    assert!(!may_share(&[], Some(OsStr::new(""))));
}

#[test]
fn the_callers_own_flag_wins_in_both_spellings() {
    assert!(!may_share(&["--target-dir", "/mine"], None));
    assert!(!may_share(&["--target-dir=/mine"], None));
    assert!(!may_share(&["--release", "--target-dir", "/mine"], None));
}

/// After `--` the tokens are the test binary's and say nothing about where
/// cargo builds, so one there must not suppress the shared directory.
/// Without the `take_while` this arm is the one that fails.
#[test]
fn the_same_flag_past_the_separator_is_not_cargos() {
    assert!(may_share(&["--", "--target-dir"], None));
    assert!(may_share(&["--", "--target-dir=/not-cargos"], None));
    assert!(may_share(&["--nocapture", "--", "--target-dir"], None));
}

/// One before and one after: the one before is cargo's and decides it.
#[test]
fn a_flag_on_each_side_of_the_separator_is_decided_by_the_first() {
    assert!(!may_share(
        &["--target-dir", "/mine", "--", "--target-dir"],
        None
    ));
}

/// `--target` selects a triple and is not this flag. A prefix test written
/// without the `=` would swallow it, and cross-compiling would silently
/// lose the shared directory.
#[test]
fn a_neighbouring_flag_is_not_mistaken_for_it() {
    assert!(may_share(&["--target", "x86_64-unknown-linux-gnu"], None));
    assert!(may_share(&["--target-dirty-is-not-a-flag"], None));
}

#[test]
fn a_bare_separator_alone_changes_nothing() {
    assert!(may_share(&["--"], None));
}

/// Cargo honours this spelling too, and reading only the first one leaves
/// a machine that has already chosen a build directory getting a second.
#[test]
fn the_build_spelling_of_the_variable_counts_as_set() {
    // The value `inherited_target_dir` would have found, either way round.
    assert!(!may_share(
        &[],
        Some(OsStr::new("/set/via/cargo_build_target_dir"))
    ));
}

/// The report counts what ran, and the benches tree runs outside `trees`.
/// Before this, seven trees plus benches printed `7 tree(s) green`, and a
/// benches-only repository printed `1 of 0 tree(s) failed`.
#[test]
fn the_report_counts_the_benches_tree_it_also_ran() {
    assert_eq!(ran_count(7, true), 8);
    assert_eq!(ran_count(7, false), 7);
    assert_eq!(ran_count(0, true), 1);
    assert_eq!(ran_count(0, false), 0);
}

fn tree(what: &'static str, own_root: bool) -> Tree {
    Tree {
        what,
        dir: PathBuf::from("/nowhere"),
        because: "fixture",
        own_root,
        members: false,
        packages: Vec::new(),
    }
}

/// The property the whole change is for, which nothing asserted until a
/// reviewer found a member tool being redirected into a second build tree.
#[test]
fn only_a_tree_that_is_its_own_root_is_redirected() {
    let shared = PathBuf::from("/shared");
    assert_eq!(
        redirect_for(&tree("tool", true), Some(&shared)),
        Some(&shared)
    );
    assert_eq!(
        redirect_for(&tree("lints", true), Some(&shared)),
        Some(&shared)
    );
    assert_eq!(
        redirect_for(&tree("workspace members", false), Some(&shared)),
        None
    );
    // A tool the workspace lists in `members` reaches this with
    // `own_root == false`, and its default is already `mock/target/`.
    assert_eq!(redirect_for(&tree("tool", false), Some(&shared)), None);
}

/// Deleting the `may_share` guard must not leak a directory in through the
/// per-tree half, so the two halves are asserted independently.
#[test]
fn no_shared_directory_means_no_redirect_for_anyone() {
    assert_eq!(redirect_for(&tree("tool", true), None), None);
    assert_eq!(redirect_for(&tree("workspace members", false), None), None);
}

/// `[workspace]` in the crate's own manifest is the whole test, and a
/// crate without one is not a root however it got past `is_orphaned`.
#[test]
fn a_root_is_the_manifest_declaring_a_workspace_and_nothing_else() {
    let tmp_guard = mockspace_manifest::scratch::tempdir().unwrap();
    let tmp = tmp_guard.path().to_path_buf();
    let root = tmp.join("is-a-root");
    let member = tmp.join("is-a-member");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&member).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"r\"\n",
    )
    .unwrap();
    std::fs::write(member.join("Cargo.toml"), "[package]\nname = \"m\"\n").unwrap();

    assert!(declares_its_own_workspace(&root));
    assert!(!declares_its_own_workspace(&member));
    // A directory with no manifest at all reads as not a root rather than
    // panicking, which is what `is_orphaned` has always relied on.
    assert!(!declares_its_own_workspace(&tmp.join("nothing-here")));

    // The four a substring match gets wrong. The first two are the ones
    // that bite: a manifest naming the table in a comment or in prose was
    // handed a shared target directory it must not have, and nothing said
    // so, because the answer looks the same either way from outside.
    let cases: [(&str, bool, &str); 4] = [
        (
            "# [workspace] was removed when this became a member\n[package]\nname = \"c\"\n",
            false,
            "a commented-out table is not a declaration",
        ),
        (
            "[package]\nname = \"d\"\ndescription = \"how [workspace] roots behave\"\n",
            false,
            "the word inside a string is not a declaration",
        ),
        (
            "[workspace.package]\nversion = \"0.1.0\"\n\n[package]\nname = \"e\"\n",
            true,
            "a dotted workspace table defines the key just as the bare one does, \
             and cargo reads the manifest as a root either way",
        ),
        (
            "[package\nname = \"f\"\n",
            false,
            "a manifest that does not parse is not a root, which is the answer \
             cargo gives it too",
        ),
    ];
    for (i, (text, want, why)) in cases.iter().enumerate() {
        let dir = tmp.join(format!("case-{i}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Cargo.toml"), text).unwrap();
        assert_eq!(
            declares_its_own_workspace(&dir),
            *want,
            "{why}; manifest was {text:?}"
        );
    }

    std::fs::remove_dir_all(&tmp).ok();
}

#[test]
fn a_plain_run_gets_the_generated_config_before_the_callers_flags() {
    let config = Path::new("/w/mock/target/state/cargo.toml");
    let target = PathBuf::from("/t");
    let argv = |c: &std::process::Command| {
        c.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    };
    let with = argv(&plain_command(
        Path::new("."),
        Some(&target),
        Some(config),
        &["--config", "x=1", "--", "--nocapture"],
    ));
    assert_eq!(with, [
        "test",
        "--target-dir",
        "/t",
        "--config",
        "/w/mock/target/state/cargo.toml",
        "--no-fail-fast",
        "--config",
        "x=1",
        "--",
        "--nocapture"
    ]);
    let without = argv(&plain_command(Path::new("."), None, None, &["--release"]));
    assert_eq!(without, ["test", "--no-fail-fast", "--release"]);
}

fn words(a: &[&str]) -> Vec<String> {
    cargo_args(a)
}

/// What `crate::suite` reads is not cargo's, so no cargo is given it, and the
/// words a user meant for cargo are kept as written.
#[test]
fn the_flags_the_suite_reads_are_not_passed_to_cargo() {
    assert_eq!(
        words(&["--full", "--debug", "--no-debug", "--features", "x", "--plain"]),
        ["--features", "x"]
    );
}

/// A word a valued flag of the table takes is that flag's value, so cargo is given it, and a word
/// after `--` is the test binaries', so they are given it: the verb reads neither as its own.
#[test]
fn a_value_and_a_word_after_the_separator_are_not_the_verbs() {
    assert_eq!(words(&["--features", "--plain", "--full"]), [
        "--features",
        "--plain"
    ]);
    assert_eq!(words(&["--target-dir", "--read-only"]), [
        "--target-dir",
        "--read-only"
    ]);
    assert_eq!(words(&["--read-only", "--", "--read-only"]), [
        "--",
        "--read-only"
    ]);
}

/// Asking for a crate's symbols chooses it, which cargo is told as `-p`: a
/// plain `cargo test` given neither would run every member.
#[test]
fn a_named_debug_crate_is_a_package_for_cargo() {
    assert_eq!(words(&["--debug=a,b", "--release"]), [
        "-p",
        "a",
        "-p",
        "b",
        "--release"
    ]);
}

/// After `--` the words are the test binaries', and one of them may be spelled
/// like a flag of ours.
#[test]
fn the_words_after_the_separator_are_left_alone() {
    assert_eq!(
        words(&["--debug", "--", "--debug", "--debug=x", "--full"]),
        ["--", "--debug", "--debug=x", "--full"]
    );
}

// --- the copy of the generated lint crate, which this run's own load wrote -------

#[test]
fn a_copy_this_worktree_wrote_is_a_tree_to_test() {
    let dir = PathBuf::from("/work/mock/target/mockspace-lints/crate");
    let tree = lints_tree(Some(&dir)).expect("a copy is a tree");
    assert_eq!(tree.dir, dir);
    assert_eq!(tree.what, "lints");
    // its own cargo root, so it is built into the shared target directory and is no member
    assert!(tree.own_root);
    assert!(!tree.members);
    assert!(tree.packages.is_empty());
    assert!(
        redirect_for(&tree, Some(&PathBuf::from("/shared"))).is_some(),
        "the copy joins the shared target directory of the trees that are their own root"
    );
}

#[test]
fn a_worktree_with_no_copy_says_so_and_tests_its_other_trees() {
    assert!(
        lints_tree(None).is_none(),
        "no copy, no lints tree and no failure"
    );
    let note = test_lints::no_copy_note();
    assert!(note.contains("wrote no copy"), "{note}");
    assert!(note.contains("tests are not in this run"), "{note}");
    assert!(note.contains("launcher"), "{note}");
}

fn args_of(cmd: &std::process::Command) -> Vec<String> {
    cmd.get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn the_copy_is_tested_with_the_locked_flag() {
    let dir = PathBuf::from("/work/mock/target/mockspace-lints/crate");
    let shared = PathBuf::from("/shared");
    let at = |words: &[String], what: &str| {
        words
            .iter()
            .position(|w| w == what)
            .unwrap_or_else(|| panic!("no `{what}` in {words:?}"))
    };

    let plain = args_of(&test_lints::lints_command(&dir, Some(&shared), &[
        "--release",
    ]));
    assert!(at(&plain, "test") < at(&plain, "--locked"), "{plain:?}");
    assert!(
        at(&plain, "--locked") < at(&plain, "--release"),
        "{plain:?}"
    );
    assert!(
        at(&plain, "--target-dir") < at(&plain, "--locked"),
        "{plain:?}"
    );

    // the words after a `--` stay the test binaries', so the flag is ahead of it
    let split = args_of(&test_lints::lints_command(&dir, None, &[
        "--",
        "--nocapture",
    ]));
    assert!(at(&split, "--locked") < at(&split, "--"), "{split:?}");

    // given once is once
    let twice = args_of(&test_lints::lints_command(&dir, None, &["--locked"]));
    assert_eq!(
        twice.iter().filter(|w| *w == "--locked").count(),
        1,
        "{twice:?}"
    );
    // but a `--locked` after the separator is a test binary's word, and the flag is still added
    let after = args_of(&test_lints::lints_command(&dir, None, &["--", "--locked"]));
    assert_eq!(
        after.iter().filter(|w| *w == "--locked").count(),
        2,
        "{after:?}"
    );
}

/// Every `cargo test` the verb starts is given `--no-fail-fast` once, ahead of a
/// `--` of the caller's, and not at all where the caller gave it: cargo refuses it
/// twice. A `--no-fail-fast` after the separator is a test binary's word, and the
/// verb's is still given. The lints tree is one of the commands, since it is run
/// through the same function.
#[test]
fn every_cargo_test_the_verb_starts_is_given_no_fail_fast_once() {
    let dir = PathBuf::from("/work/mock/tools/x");
    let count = |args: &[&str]| {
        let cmd = args_of(&plain_command(&dir, None, None, args));
        let n = cmd.iter().filter(|w| *w == "--no-fail-fast").count();
        (n, cmd)
    };
    let (n, cmd) = count(&[]);
    assert_eq!(n, 1, "{cmd:?}");
    let (n, cmd) = count(&["--release"]);
    assert_eq!(n, 1, "{cmd:?}");
    let (n, cmd) = count(&["--no-fail-fast", "--release"]);
    assert_eq!(n, 1, "the caller's own is the only one: {cmd:?}");
    let (n, cmd) = count(&["--", "--no-fail-fast"]);
    assert_eq!(n, 2, "after the separator it is a test binary's: {cmd:?}");
    let at = |cmd: &[String], w: &str| cmd.iter().position(|a| a == w).unwrap();
    assert!(
        at(&cmd, "--no-fail-fast") < at(&cmd, "--"),
        "the verb's is ahead of the separator: {cmd:?}"
    );
    let lints = args_of(&test_lints::lints_command(&dir, None, &["--release"]));
    assert_eq!(
        lints.iter().filter(|w| *w == "--no-fail-fast").count(),
        1,
        "{lints:?}"
    );
}

#[test]
fn a_copy_with_no_lock_is_a_failed_tree_and_not_a_run_of_cargo() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    // It says so, naming the copy and the flag it cannot be held to.
    let why = test_lints::untestable(tmp.path()).expect("a copy with no lock is untestable");
    assert!(
        why.contains("no Cargo.lock") && why.contains("--locked"),
        "{why}"
    );
    assert!(why.contains(&tmp.path().display().to_string()), "{why}");
    std::fs::write(tmp.path().join("Cargo.lock"), "").unwrap();
    assert_eq!(
        test_lints::untestable(tmp.path()),
        None,
        "the control: a copy with a lock"
    );
    // No cargo is started for it: a copy whose directory is gone has no lock either, and a cargo
    // started there would fail to start, which is a tree that could not be started. The run says
    // why, naming the copy, on what it was given to say it on.
    let gone = tmp.path().join("gone");
    let mut said = Vec::new();
    assert_eq!(
        test_lints::run_copy(&gone, None, &[], &mut said),
        test_lints::Ran::Failed
    );
    let said = String::from_utf8(said).unwrap();
    assert!(
        said.contains("no Cargo.lock") && said.contains(&gone.display().to_string()),
        "the run says why: {said:?}"
    );
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// A bare run of a workspace above `mock/` names its members and drops the selection of its
/// own, which would have chosen the root package or every member.
#[test]
fn a_bare_run_names_the_members_and_drops_the_workspace_selection() {
    let got = with_members_named(&names(&["a", "b", "c"]), &[], &names(&["b"]), &[
        "--workspace",
        "--exclude",
        "b",
        "--release",
        "--",
        "--workspace",
    ]);
    assert_eq!(
        got,
        names(&["-p", "a", "-p", "c", "--release", "--", "--workspace"])
    );
    let got = with_members_named(&names(&["a"]), &[], &[], &["--all", "--exclude=x", "--lib"]);
    assert_eq!(got, names(&["-p", "a", "--lib"]));
}

/// The members tree is left out only where it names members, the run names no package, and every
/// member is excluded.
#[test]
fn every_member_excluded_is_true_only_where_the_list_is_all_excluded() {
    let members = names(&["a", "b"]);
    assert!(every_member_excluded(&members, &[], &names(&["a", "b"])));
    assert!(every_member_excluded(
        &members,
        &[],
        &names(&["b", "c", "a"])
    ));
    assert!(!every_member_excluded(&members, &[], &names(&["a"])));
    assert!(!every_member_excluded(&members, &[], &[]));
    assert!(!every_member_excluded(&[], &[], &names(&["a"])));
    assert!(!every_member_excluded(
        &members,
        &names(&["a"]),
        &names(&["a", "b"])
    ));
}

/// A run that names a package chose, and a tree with nothing to name has no list to give.
#[test]
fn a_run_that_names_a_package_or_a_tree_with_no_members_is_left_alone() {
    let args = ["--workspace", "-p", "x"];
    assert_eq!(
        with_members_named(&names(&["a"]), &names(&["x"]), &[], &args),
        names(&args)
    );
    assert_eq!(with_members_named(&[], &[], &[], &args), names(&args));
}
