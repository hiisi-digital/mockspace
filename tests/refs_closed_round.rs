//! A round closed where the closed rounds live on a data ref. The close takes its flat files off the
//! branch and leaves the closed ones to the ref, so no gate finds a file in two places, and a branch
//! that tracks one all the same is freed by the command the engine names.

#[path = "common/ambient.rs"]
mod ambient;
mod refs_e2e;

use refs_e2e::daily::{migrated, seat};
use refs_e2e::{Clone, tip};

const ROUND: &str = "202612010000-ab12";
const FILES: [&str; 3] = [
    "202612010000-ab12_changelist.doc.lock.md",
    "202612010000-ab12_changelist.src.lock.md",
    "202612010000-ab12_topic.a-thing.md",
];

fn closed(name: &str) -> String {
    format!("mock/design_rounds/{ROUND}/{name}")
}

/// A round locked whole and committed on the branch, flat as an open round is, in the place of the one
/// the consumer has begun.
fn lock_a_round(c: &Clone) {
    c.remove("mock/design_rounds/202604010000_changelist.doc.md");
    for name in FILES {
        let text = format!("# a round file\n\n{name} says something.\n");
        c.write(&format!("mock/design_rounds/{name}"), text.as_bytes());
    }
    c.commit_all("docs: a round");
}

fn said_of_the_branch(c: &Clone) -> String {
    let said = c.run(&["check"]).all();
    said.lines()
        .filter(|l| l.contains("the branch still has tracked"))
        .collect()
}

// Mutation: commit every file the close touched, as where no ref holds a round.
#[test]
fn a_close_leaves_the_closed_round_to_the_ref_that_holds_it() {
    let (w, _) = migrated();
    let c = seat(&w, "a");
    lock_a_round(&c);
    let close = c.ok(&["close", "--auto-commit"]);
    let branch = c.git(&["ls-files", "mock/design_rounds"]);
    assert!(
        !branch.contains(ROUND),
        "the round is on the branch still or again:\n{branch}"
    );
    assert!(
        branch.contains("202611010000_topic.open.md"),
        "the control: an open topic stays\n{branch}"
    );
    let status = c.git(&["status", "--porcelain"]);
    assert_eq!(
        status, "",
        "the close leaves nothing to commit on the branch"
    );
    assert_eq!(
        said_of_the_branch(&c),
        "",
        "a gate finds the round in two places"
    );
    // what it names saves the round, every byte of it
    let save = "cargo mock data-refs commit rounds";
    assert!(close.all().contains(save), "{}", close.all());
    let before = tip(&w, "rounds");
    c.ok(&["data-refs", "commit", "rounds"]);
    assert_ne!(tip(&w, "rounds"), before, "the ref has a commit of it");
    let held = w.remote_git(&["ls-tree", "-r", "--name-only", "refs/heads/mock/rounds"]);
    for name in FILES.into_iter().chain([".meta"]) {
        assert!(
            held.contains(&format!("{ROUND}/{name}")),
            "{name} is not in the ref:\n{held}"
        );
        assert!(c.exists(&closed(name)), "{name} is not on disk");
    }
}

// Mutation: name the branch's commit alone, as where no ref holds a round.
#[test]
fn a_close_that_commits_nothing_says_what_saves_each_half() {
    let (w, _) = migrated();
    let c = seat(&w, "a");
    lock_a_round(&c);
    let close = c.ok(&["close"]).all();
    let holds = format!("holds {} of the files", FILES.len() + 2);
    assert!(
        close.contains(&holds),
        "the files and the two the close writes: {close}"
    );
    assert!(
        close.contains("cargo mock data-refs commit rounds"),
        "{close}"
    );
    // the two it prints, as it prints them
    c.git(&["add", "mock/design_rounds"]);
    c.commit_staged("chore: close the round");
    c.ok(&["data-refs", "commit", "rounds"]);
    assert_eq!(c.git(&["status", "--porcelain", "mock/design_rounds"]), "");
    assert_eq!(said_of_the_branch(&c), "");
    let held = w.remote_git(&["ls-tree", "-r", "--name-only", "refs/heads/mock/rounds"]);
    assert!(held.contains(&format!("{ROUND}/{}", FILES[0])), "{held}");
}

#[test]
fn a_topic_filed_under_a_closed_round_goes_to_the_ref_too() {
    let (w, _) = migrated();
    let c = seat(&w, "a");
    lock_a_round(&c);
    c.ok(&["close", "--auto-commit"]);
    c.ok(&["data-refs", "commit", "rounds"]);
    c.ok(&["close", "--take", "202611010000_topic.open.md", "--auto-commit"]);
    assert!(c.exists(&closed("202611010000_topic.open.md")));
    let branch = c.git(&["ls-files", "mock/design_rounds"]);
    assert!(!branch.contains("202611010000_topic.open.md"), "{branch}");
    assert_eq!(said_of_the_branch(&c), "");
}

#[test]
fn a_closed_round_the_branch_tracks_is_freed_by_the_command_the_engine_names() {
    let (w, _) = migrated();
    let c = seat(&w, "a");
    lock_a_round(&c);
    c.ok(&["close", "--auto-commit"]);
    let dir = format!("mock/design_rounds/{ROUND}");
    c.git(&["add", "-f", "--sparse", "--", &dir]);
    c.commit_staged("chore: a closed round on the branch");
    let said = said_of_the_branch(&c);
    assert!(
        said.contains("git rm --cached --sparse"),
        "the control: {said:?}"
    );
    assert!(
        said.contains("cargo mock data-refs commit rounds"),
        "what saves them is said: {said:?}"
    );
    c.git(&["rm", "-r", "-q", "--cached", "--sparse", "--", &dir]);
    c.commit_staged("chore: free the round");
    assert_eq!(said_of_the_branch(&c), "");
    assert!(c.exists(&closed(FILES[0])), "the files stay on disk");
}
