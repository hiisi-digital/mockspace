//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which paths of a command the write guard takes for written.
//!
//! The clone is in TOPIC, where nothing under the crates may be written, so a command is refused
//! exactly where one of its paths there is judged.

use std::path::PathBuf;

use super::command_tree_tests::{DOC, IMPL, TOPIC, clone_and_tree, guard_says, wrong};
use super::write_guard_phase_tests::{git, passed, refused};

const L: &str = "mock/crates/x/src/lib.rs";
const X: &str = "mock/crates/x";

#[test]
fn every_way_to_write_a_file_is_seen() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let all = vec![
        // edited in place, however the option is written
        format!("perl -pi -e s/a/b/ {L}"),
        format!("perl -0777 -pi -e s/a/b/ {L}"),
        format!("perl -pi.bak -e s/a/b/ {L}"),
        format!("perl -pi -E 's/a/b/' {L}"),
        format!("sed -E -i s/a/b/ {L}"),
        format!("sed -Ei s/a/b/ {L}"),
        format!("sed -n -i p {L}"),
        format!("sed --in-place=.b s/a/b/ {L}"),
        format!("sed -e s/a/b/ -i {L}"),
        format!("gawk -i inplace '{{print}}' {L}"),
        // a redirect with nothing else beside it
        format!("cat > {L}"),
        format!("cat > {L} <<'EOF'\npub struct B;\nEOF"),
        format!("echo x >> {L}"),
        format!("echo x >{L}"),
        format!("make &> {L}"),
        format!("> {L}"),
        format!(">{L} cat /tmp/x"),
        format!("A=1 > {L}"),
        format!("echo x 3<>{L}"),
        format!("cd > {L}"),
        format!("popd > {L}"),
        format!("(cat /tmp/a; cat /tmp/b) > {L}"),
        format!("{{ cat /tmp/a; }} > {L}"),
        // the other programs that write a path they are given
        format!("touch {L}"),
        format!("truncate -s 0 {L}"),
        format!("unlink {L}"),
        format!("ln -s /tmp/a {L}"),
        format!("rsync /tmp/a.rs {L}"),
        format!("rsync -av --exclude target /tmp/src/ {X}/src/"),
        format!("rsync -a /tmp/src/ {X}/src/ --exclude target"),
        format!("rsync -a --remove-source-files {X}/src/ /tmp/out/"),
        // a program known by its name wherever it stands and however it is called
        format!("(rm {L})"),
        format!("ls;rm {L}"),
        format!("/bin/rm {L}"),
        format!("\"rm\" {L}"),
        // handed to a writer by another program
        format!("find {X} -name '*.rs' -delete"),
        // a whole directory of the mock directory, which is every file in it
        "rm -rf mock/crates".to_string(),
        "find mock/crates -name '*.rs' | xargs rm".to_string(),
        format!("cd {X} && find -name '*.rs' -delete"),
        format!("find {X} -name '*.rs' -exec perl -pi -e s/a/b/ {{}} +"),
        format!("find {X} -name '*.rs' | xargs perl -pi -e s/a/b/"),
        format!("find {X} -name '*.rs' | xargs -n 1 touch"),
        format!("for f in {X}/src/*.rs; do perl -pi -e s/a/b/ \"$f\"; done"),
        format!("for f in {X}/src/*.rs; do echo x > \"${{f}}\"; done"),
        "cd mock/crates && for f in x/src/*.rs; do perl -pi -e s/a/b/ $f; done".to_string(),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_command_that_only_reads_a_gated_path_passes() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let all = vec![
        format!("cat {L} > /tmp/out"),
        format!("grep -rn foo {L} 2>/dev/null"),
        "grep -rn foo mock/crates > /tmp/out 2>&1".to_string(),
        "cd mock/crates && cargo test > /tmp/log 2>&1".to_string(),
        format!("cd {X} && cargo test > $LOG"),
        format!("cd {X} && cargo test > \"$LOG/x.txt\" 2>&1"),
        format!("cd {X} && make > >(cat)"),
        format!("sed -n 1,20p {L}"),
        format!("perl -ne print {L}"),
        format!("perl -MList::Util -e print {L}"),
        format!("awk '{{print}}' {L} > /tmp/o"),
        format!("rsync -a {X}/src/ /tmp/out/"),
        format!("rsync -a {X}/src/ host:{X}/src/"),
        format!("touch -r {L} /tmp/x"),
        format!("ln -sf {L} /tmp/link"),
        format!("find {X} -name '*.rs' | xargs sed -n 1p"),
        format!("find {X} -name '*.rs' -exec grep foo {{}} +"),
        format!("for f in {X}/src/*.rs; do cat $f; done"),
        // the rounds read by a pattern beside a word that writes
        "cat mock/design_rounds/*.md | tee /tmp/x".to_string(),
        "ls mock/design_rounds/*.md; rm /tmp/x".to_string(),
        format!("for f in {X}/a.rs {X}/b.rs; do wc -l < $f; done"),
        // an item under a path of its own is a file somewhere else
        format!("for f in {X}/src/*.rs; do grep -c A $f > /tmp/out/$f; done"),
        format!("for f in {X}/src/*.rs; do diff $f /tmp/b/$f > /tmp/$f.diff; done"),
        format!("git log -- {L}"),
        format!("git diff main -- {L} > /tmp/d.patch"),
        format!("echo \"touch {L}\""),
    ];
    let bad = wrong(&repo, all, |o| passed(o));
    assert!(bad.is_empty(), "refused: {bad:#?}");
}

#[test]
fn what_git_takes_from_another_commit_is_written_and_what_it_puts_back_is_not() {
    let (repo, tree) = clone_and_tree(TOPIC, TOPIC);
    std::fs::write(repo.join("README.md"), "read me\n").unwrap();
    let taken = vec![
        format!("git checkout side -- {L}"),
        format!("git checkout side {L}"),
        format!("git checkout HEAD~1 -- {L}"),
        format!("git restore --source=side {L}"),
        format!("git restore -s side -- {L}"),
        format!("git restore --staged --worktree --source side {L}"),
        format!("git -C {} checkout side -- {L}", tree.display()),
    ];
    let bad = wrong(&repo, taken, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
    let put_back = vec![
        format!("git checkout -- {L}"),
        format!("git checkout {L}"),
        format!("git checkout HEAD -- {L}"),
        format!("git restore {L}"),
        // two files, the first of which no commit is called
        format!("git checkout README.md {L}"),
        format!("git checkout --ours {L} README.md"),
        format!("git checkout --theirs Cargo.lock {L}"),
        format!("git restore --source=HEAD {L}"),
        // the index alone
        format!("git restore --staged --source side {L}"),
        // a branch, whatever it is called
        "git checkout side".to_string(),
        "git checkout -b fix/mock/crates/x.rs".to_string(),
    ];
    let bad = wrong(&repo, put_back, |o| passed(o));
    assert!(bad.is_empty(), "refused: {bad:#?}");
}

const ROUND: &str = "mock/design_rounds/202608010101-abandoned";

/// A clone in `phase` with an archived round holding a topic and a locked changelist.
fn with_an_archived_round(phase: &[&str]) -> PathBuf {
    let (repo, _) = clone_and_tree(phase, phase);
    let dir = repo.join(ROUND);
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["202608010101_topic.x.md", "202608010101_changelist.doc.lock.md"] {
        std::fs::write(dir.join(name), "# a round file\n").unwrap();
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "chore: an archived round",
    ]);
    repo
}

#[test]
fn a_topic_of_an_archived_round_is_copied_out_to_be_filed_again() {
    let old = format!("{ROUND}/202608010101_topic.x.md");
    let new = "mock/design_rounds/202609070101_topic.x.md";
    let copies = vec![
        format!("cp {old} {new}"),
        format!("cp \"{old}\" \"{new}\""),
        format!("cat {old} > {new}"),
        format!("D=mock/design_rounds; cp {old} $D/202609070101_topic.x.md"),
        format!(
            "cd mock/design_rounds && cp 202608010101-abandoned/202608010101_topic.x.md 202609070101_topic.x.md"
        ),
        format!("cp {old} mock/design_rounds/"),
        format!("cp {old} mock/design_rounds"),
        format!("cp {old} /tmp/a_topic.y.md mock/design_rounds/"),
        format!("cp -t mock/design_rounds {old}"),
    ];
    let repo = with_an_archived_round(TOPIC);
    let bad = wrong(&repo, copies.clone(), |o| passed(o));
    assert!(
        bad.is_empty(),
        "the source was judged, or the directory: {bad:#?}"
    );
    // the controls: a topic is filed in TOPIC alone, and nothing goes into the archive or out of it
    let kept = vec![
        format!("cp /tmp/x.md {old}"),
        format!("cp /tmp/x.md {ROUND}/"),
        format!("cp /tmp/a_topic.b.md {ROUND}/"),
        format!("mv {old} {new}"),
        format!("mv {old} mock/design_rounds/"),
        format!("cp {ROUND}/202608010101_changelist.doc.lock.md mock/design_rounds/"),
        // filing one beside it lets nothing else by
        format!("cp /tmp/a_topic.b.md mock/design_rounds/; rm -r mock/design_rounds/"),
        "cp /tmp/a_topic.b.md mock/design_rounds/ && rm mock/design_rounds/*".to_string(),
        "rm mock/design_rounds/*.md".to_string(),
        "rm -r mock".to_string(),
    ];
    let bad = wrong(&repo, kept, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
    let repo = with_an_archived_round(IMPL);
    let bad = wrong(&repo, copies, refused);
    assert!(bad.is_empty(), "filed outside TOPIC: {bad:#?}");
}

#[test]
fn a_copy_into_a_directory_is_judged_by_the_file_that_lands_there() {
    // in DOC the template may be written and the source file may not
    let (repo, _) = clone_and_tree(DOC, DOC);
    std::fs::create_dir_all(repo.join(X).join("src")).unwrap();
    for command in [
        format!("cp /tmp/lib.rs {X}/src/"),
        format!("cp /tmp/lib.rs {X}/src"),
        format!("cp -t {X}/src /tmp/lib.rs"),
        format!("mv /tmp/lib.rs {X}/src/"),
        format!("install -m 644 /tmp/a.rs /tmp/b.rs {X}/src"),
        format!("cp /tmp/a.md /tmp/b.rs {X}/src"),
    ] {
        assert!(refused(&guard_says(&repo, &command)), "{command}");
    }
    for command in [format!("cp /tmp/DESIGN.md.tmpl {X}/"), format!("mv /tmp/DESIGN.md.tmpl {X}")] {
        assert!(passed(&guard_says(&repo, &command)), "{command}");
    }
}
