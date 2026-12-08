use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use super::*;
use crate::custom_lints::copy::{self, copy_dir};
use crate::custom_lints::store::lock_dir;

/// A key directory as a load leaves it: the generated crate, and a lock where `lock` says.
fn key_dir(tmp: &Path, lock: Option<&str>) -> PathBuf {
    let dir = tmp.join("shared").join("k");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"mockspace-lints-k\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("src").join("lib.rs"), "mod one;\n").unwrap();
    if let Some(text) = lock {
        std::fs::write(dir.join("Cargo.lock"), text).unwrap();
    }
    dir
}

#[test]
fn every_run_records_its_owner_for_the_reaper_and_leaves_no_pointer() {
    // A one-tool build records its owner like the whole one, which the reaper reads. Nothing is
    // recorded for a test run to find a crate by: the copy is the handle the load returns.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let whole = tmp.path().join("shared").join("whole");
    std::fs::create_dir_all(&whole).unwrap();
    let mock = tmp.path().join("one").join("mock");
    record_owner(&whole, &mock).unwrap();
    assert_eq!(
        std::fs::read_to_string(whole.join(OWNER)).unwrap(),
        mock.display().to_string()
    );
    let local = crate::build_dir::lint_crate_dir(&mock);
    let names: Vec<_> = std::fs::read_dir(&local)
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    assert!(
        names.is_empty(),
        "the worktree holds {names:?} beside its target for a test run"
    );
}

#[test]
fn a_scoped_build_never_replaces_the_copy_the_test_run_reads() {
    // A one-tool crate has no lint modules, so a copy of it would be a test run green over no lints, and
    // it would replace the copy of the last whole run. Mutation: `wanted` ignores the scope, and the
    // first assertion fails.
    let files = vec!["a_lint".to_string()];
    assert!(
        !copy::wanted(Some("ticket-add"), &files),
        "a one-tool build writes no copy"
    );
    // the controls: the whole run with lint files writes one, and one with none writes none
    assert!(copy::wanted(None, &files));
    assert!(
        !copy::wanted(None, &[]),
        "a repo with no lint file has no lint tests to copy"
    );
}

#[test]
fn the_copy_is_written_in_the_hold_of_the_lock_and_holds_what_the_shared_crate_held() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let locked = "[[package]]\nname = \"mockspace-lints-k\"\n";
    let gen_dir = key_dir(tmp.path(), Some(locked));
    let mock = tmp.path().join("one").join("mock");
    let own = copy::copy_name(&gen_dir, &mock);

    // The caller holds the key directory's lock; a write that took it too would wait on itself.
    let held = lock_dir(&gen_dir).unwrap();
    let (done, wrote) = mpsc::channel();
    let (g, m) = (gen_dir.clone(), mock.clone());
    std::thread::spawn(move || {
        let _ = done.send(copy::write_copy(&g, &m));
    });
    let dir = wrote
        .recv_timeout(Duration::from_secs(60))
        .expect("the copy is written while the key directory is held, taking no lock of its own")
        .unwrap()
        .expect("a key directory with a lock has a copy");
    drop(held);

    assert_eq!(dir, copy_dir(&mock));
    // what the shared crate held, but for the one name that makes the copy a package of its own
    for file in ["Cargo.toml", "Cargo.lock", "src/lib.rs"] {
        let held = std::fs::read_to_string(gen_dir.join(file))
            .unwrap()
            .replace("name = \"mockspace-lints-k\"", &format!("name = \"{own}\""));
        assert_eq!(
            std::fs::read_to_string(dir.join(file)).unwrap(),
            held,
            "{file}"
        );
    }
    assert!(own.starts_with("mockspace-lints-k-"), "{own}");
    // That a load calls this before it lets the lock go is held over a real load, by
    // `a_verbs_own_load_waits_on_a_peers_hold`, which asks for the lock where the copy is written.
}

#[test]
fn two_worktrees_copies_are_two_packages_so_a_shared_target_tells_them_apart() {
    // Cargo names a path package's build by name, version and the path from its own root, and each
    // copy is a root. Same name in one target directory is one build: the worktree tested second
    // would be found fresh from the first's binary. Mutation: `copy_name` returns the key's name.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let gen_dir = key_dir(
        tmp.path(),
        Some("[[package]]\nname = \"mockspace-lints-k\"\n"),
    );
    let one = tmp.path().join("one").join("mock");
    let two = tmp.path().join("two").join("mock");
    assert_ne!(
        copy::copy_name(&gen_dir, &one),
        copy::copy_name(&gen_dir, &two)
    );
    // the control: one worktree keeps its name from run to run, or cargo's freshness would never hold
    assert_eq!(
        copy::copy_name(&gen_dir, &one),
        copy::copy_name(&gen_dir, &one)
    );
    let a = copy::write_copy(&gen_dir, &one).unwrap().unwrap();
    let b = copy::write_copy(&gen_dir, &two).unwrap().unwrap();
    let name = |d: &Path| {
        let text = std::fs::read_to_string(d.join("Cargo.toml")).unwrap();
        text.lines()
            .find(|l| l.starts_with("name = "))
            .unwrap()
            .to_string()
    };
    assert_ne!(name(&a), name(&b));
}

#[test]
fn a_library_found_by_identity_leaves_a_copy_with_the_lock_it_stands_on() {
    // No build ran: the lock in the key directory is the one the identity read wrote or the seed
    // left, and the copy carries exactly it. With no lock there is nothing to name, so no copy.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let seeded = "version = 4\n\n[[package]]\nname = \"k\"\nversion = \"0.0.0\"\n";
    let gen_dir = key_dir(tmp.path(), Some(seeded));
    let mock = tmp.path().join("one").join("mock");
    let dir = copy::write_copy(&gen_dir, &mock).unwrap().unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("Cargo.lock")).unwrap(),
        seeded
    );

    let bare = tmp.path().join("two");
    let no_lock = key_dir(&bare, None);
    let other = bare.join("mock");
    assert_eq!(copy::write_copy(&no_lock, &other).unwrap(), None);
    assert!(
        !copy_dir(&other).exists(),
        "a copy without its lock would be resolved afresh"
    );
}

#[test]
fn a_whole_build_records_its_duplicate_tool_names() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = tmp.path().join("mock");
    assert_eq!(
        duplicates_of(&mock),
        None,
        "nothing is recorded before a whole build"
    );
    record_duplicates(&mock, &["audit".to_string(), "sweep".to_string()]).unwrap();
    assert_eq!(
        duplicates_of(&mock),
        Some(vec!["audit".to_string(), "sweep".to_string()])
    );
    // the control: a whole build with none is a record of none, which is not the absent file
    record_duplicates(&mock, &[]).unwrap();
    assert_eq!(duplicates_of(&mock), Some(Vec::new()));
}

#[test]
fn a_scoped_run_refuses_a_recorded_duplicate_and_builds_the_rest_alone() {
    let rec = Some(vec!["audit".to_string()]);
    assert_eq!(
        plan_scoped(rec.clone(), "audit"),
        ScopedPlan::Refuse(vec!["audit".to_string()])
    );
    assert_eq!(plan_scoped(rec, "ticket-add"), ScopedPlan::OneTool);
    assert_eq!(plan_scoped(Some(Vec::new()), "audit"), ScopedPlan::OneTool);
}

#[test]
fn a_scoped_run_with_no_record_builds_the_tool_with_the_packs_only() {
    assert_eq!(plan_scoped(None, "ticket-add"), ScopedPlan::OneToolAndPacks);
}

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_worktree_with_no_record_reads_the_newest_a_sibling_left() {
    // A ticket seat or a helper's clone has never run a whole build. With no record its first run of one
    // tool took the whole build, every lint and tool in release, past an hour in a helper container.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let main = tmp.path().join("main");
    std::fs::create_dir_all(main.join("mock")).unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["commit", "-q", "--allow-empty", "-m", "root"]);
    let seat = tmp.path().join("seat");
    git(&main, &["worktree", "add", "-q", seat.to_str().unwrap()]);
    let seat_mock = seat.join("mock");
    // the control: nothing recorded anywhere, so the run builds the tool with the packs
    assert_eq!(duplicates_for_run(&seat, &seat_mock), None);
    assert_eq!(
        plan_scoped(duplicates_for_run(&seat, &seat_mock), "ticket-add"),
        ScopedPlan::OneToolAndPacks
    );
    record_duplicates(&main.join("mock"), &["check".to_string()]).unwrap();
    assert_eq!(
        duplicates_for_run(&seat, &seat_mock),
        Some(vec!["check".to_string()])
    );
    assert_eq!(
        plan_scoped(duplicates_for_run(&seat, &seat_mock), "ticket-add"),
        ScopedPlan::OneTool
    );
    assert_eq!(
        plan_scoped(duplicates_for_run(&seat, &seat_mock), "check"),
        ScopedPlan::Refuse(vec!["check".to_string()]),
        "a name the sibling's whole build found twice is still refused"
    );
    // the worktree's own record wins over a sibling's
    std::fs::create_dir_all(&seat_mock).unwrap();
    record_duplicates(&seat_mock, &[]).unwrap();
    assert_eq!(duplicates_for_run(&seat, &seat_mock), Some(vec![]));
}
