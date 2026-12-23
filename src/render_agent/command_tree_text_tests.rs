//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the write guard makes of text a command carries, and of a copy's two ends.
//!
//! A script or a message is text to the shell. It belongs to the command it is given to, in an
//! argument or in a here-document, and a script runs in that command's directory.

use super::command_tree_tests::{DOC, IMPL, TOPIC, clone_and_tree, guard_says, wrong};
use super::write_guard_phase_tests::{passed, refused};

const L: &str = "mock/crates/x/src/lib.rs";

/// Commands that write the source file of the directory `at` from a script.
fn scripts_run_in(at: &str) -> Vec<String> {
    vec![
        format!("cd {at} && python3 - <<'EOF'\np='{L}'\nopen(p,'w').write('x')\nEOF\nrm -f /tmp/x"),
        format!("cd {at} && python3 - <<'EOF' && rm -f /tmp/x\nopen('{L}','w').write('x')\nEOF"),
        format!("cd {at} && bash <<'EOF'\nrm {L}\nEOF"),
        format!("(cd {at} && bash <<-EOF\n\trm {L}\n\tEOF\n)"),
        format!("rm -f /tmp/x; cd {at}; cat <<'EOF' | python3 -\nopen(\"{L}\",\"w\")\nEOF"),
        format!("cd {at} && python3 -c \"open('{L}','w').write('x')\" && rm -f /tmp/x"),
    ]
}

#[test]
fn a_script_is_judged_by_the_tree_its_command_runs_in() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let bad = wrong(&repo, scripts_run_in(&tree.display().to_string()), |o| {
        passed(o)
    });
    assert!(bad.is_empty(), "the worktree is in IMPL: {bad:#?}");
    let bad = wrong(&repo, scripts_run_in("."), |o| {
        refused(o) && o.contains("Phase: TOPIC")
    });
    assert!(bad.is_empty(), "the control, in the clone: {bad:#?}");

    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let bad = wrong(&repo, scripts_run_in(&tree.display().to_string()), |o| {
        refused(o) && o.contains("Phase: TOPIC")
    });
    assert!(bad.is_empty(), "the worktree is in TOPIC: {bad:#?}");
}

#[test]
fn a_commits_message_is_not_judged_wherever_it_is_written() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let messages = vec![
        format!(
            "git commit -m \"$(cat <<'EOF'\nfix: touch {L}\n\nAnd rm it.\nEOF\n)\" && rm -f /tmp/x"
        ),
        format!("git -C . commit -F - <<'EOF'\nfix: touch {L}\nEOF\nrm -f /tmp/x"),
        format!("git commit -m 'fix: touch {L}' && rm -f /tmp/x"),
    ];
    let bad = wrong(&repo, messages.clone(), |o| passed(o));
    assert!(bad.is_empty(), "a message was taken for a path: {bad:#?}");
    // the control: the same commands with the file removed after them
    let removing = messages.iter().map(|m| format!("{m}\nrm {L}")).collect();
    let bad = wrong(&repo, removing, refused);
    assert!(bad.is_empty(), "the message hid a write: {bad:#?}");
    // and a script beside a commit is a script like any other, though the message names its path too
    let scripts = messages
        .iter()
        .flat_map(|m| {
            [
                format!("{m}\npython3 - <<'EOF'\nopen('{L}','w')\nEOF"),
                format!("{m}\npython3 -c \"open('{L}','w')\""),
            ]
        })
        .collect();
    let bad = wrong(&repo, scripts, refused);
    assert!(bad.is_empty(), "the message hid a script: {bad:#?}");
}

#[test]
fn a_copy_is_judged_by_its_destination_whichever_way_it_is_given() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let into = "mock/crates/x/src";
    let all = vec![
        format!("install -Dt {into} /tmp/a.rs"),
        format!("cp -rt {into} /tmp/a.rs"),
        format!("cp -at {into} /tmp/a.rs /tmp/b.rs"),
        format!("cp -rt{into} /tmp/a.rs"),
        format!("cp --target-directory {into} /tmp/a.rs"),
        format!("install /tmp/a.rs {L} -m 644"),
        format!("install -Dm 644 /tmp/a.rs {L}"),
        format!("install /tmp/a.rs {L} -o root -g root"),
        format!("install /tmp/a.rs {L} --mode 644"),
        format!("cp /tmp/a.rs {L} -S .bak"),
        format!("cp /tmp/a.rs {L} --suffix .bak"),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(
        bad.is_empty(),
        "the destination was taken for the source: {bad:#?}"
    );
    let out_of = vec![
        format!("cp -rt /tmp/out {L}"),
        format!("install {L} /tmp/a.rs -m 644"),
        format!("install -Dm644 {L} /tmp/a.rs"),
    ];
    let bad = wrong(&repo, out_of, |o| passed(o));
    assert!(bad.is_empty(), "the source was judged: {bad:#?}");
}

#[test]
fn what_the_guide_says_is_judged_though_it_is_only_read_is_judged() {
    let (repo, _) = clone_and_tree(DOC, DOC);
    let template = "mock/crates/x/DESIGN.md.tmpl";
    for command in [
        format!("cp {template} /tmp/old.md && cat {L}"),
        format!("for f in {template} {L}; do wc -l $f; done | tee /tmp/log"),
    ] {
        assert!(refused(&guard_says(&repo, &command)), "{command}");
    }
}
