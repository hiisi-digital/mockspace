//! The claim the shared store rests on, run for real: two worktrees of one repo
//! with different lint sources, loaded in turn and at once from one store, each
//! get their own lint and never the other's.
//!
//! `#[ignore]` because every case runs `cargo build` of a release cdylib
//! against the real `mockspace-lint-rules`, and the first one in a store builds
//! that crate's whole dependency graph. Run with `--include-ignored`.
//!
//! The control is the same race with the lock skipped. Without it the cases
//! above would pass for an engine that had no lock at all, which is what this
//! file existed to catch: deleting the `lock_dir` call left every other test
//! green.
//!
//! Every case keeps its store in a directory of its own, deleted with it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::key::is_key_name;
use super::support::git;
use super::*;
use crate::config::Config;
use crate::custom_lints::{LoadedLints, load_in};

/// A lint named `name`, in the shape the consumer lints are written.
fn lint_source(name: &str) -> String {
    format!(
        r#"use mockspace::{{CrateLint, Lint, LintContext, LintError}};
pub fn lint() -> Box<dyn CrateLint> {{ Box::new(Probe) }}
struct Probe;
impl Lint for Probe {{
    fn name(&self) -> &'static str {{ "{name}" }}
}}
impl CrateLint for Probe {{
    fn check(&self, _ctx: &LintContext) -> Vec<LintError> {{ Vec::new() }}
}}
"#
    )
}

/// Two worktrees of one clone, each carrying a lint the other does not.
struct Pair {
    _tmp:  tempfile::TempDir,
    cache: PathBuf,
    a:     PathBuf,
    b:     PathBuf,
    /// A third worktree, whose lint neither of the two shares, for warming the dependency graph.
    warm:  PathBuf,
}

/// `tag` goes in the remote, so each case has a key, and so a package name and a
/// built library path, of its own: two cases sharing a key would be one crate
/// built by two tests at once, and the race under test would be theirs.
fn pair(tag: &str) -> Pair {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let main = tmp.path().join("clone");
    std::fs::create_dir_all(main.join("mock")).unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &[
        "remote",
        "add",
        "origin",
        &format!("ssh://git@example.invalid/o/probe-{tag}.git"),
    ]);
    std::fs::write(
        main.join("mock").join("mockspace.toml"),
        "project_name = \"probe\"\n",
    )
    .unwrap();
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "one"]);

    let mut mocks = Vec::new();
    for (who, lint) in [("a", "lint-from-a"), ("b", "lint-from-b"), ("w", "lint-warm")] {
        let wt = tmp.path().join("wt").join(who);
        git(&main, &[
            "worktree",
            "add",
            "-q",
            wt.to_str().unwrap(),
            "-b",
            who,
        ]);
        let lints = wt.join("mock").join("lints");
        std::fs::create_dir_all(&lints).unwrap();
        std::fs::write(
            lints.join(format!("{}.rs", lint.replace('-', "_"))),
            lint_source(lint),
        )
        .unwrap();
        mocks.push(wt.join("mock"));
    }
    Pair {
        cache: tmp.path().join("cache"),
        warm:  mocks.pop().unwrap(),
        b:     mocks.pop().unwrap(),
        a:     mocks.pop().unwrap(),
        _tmp:  tmp,
    }
}

fn dep() -> String {
    let lint_rules = mockspace_manifest::toml_text::basic_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/lint-rules"
    ));
    format!("{{ package = \"mockspace-lint-rules\", path = {lint_rules} }}")
}

fn load_of(cache: &Path, mock: &Path) -> Result<LoadedLints, String> {
    let cfg = Config::from_dir(mock);
    load_in(cache, &cfg, &mock.join("mockspace.toml"), &dep())
        .and_then(|l| l.ok_or_else(|| "nothing to load".to_string()))
}

/// The one lint a load returned, by name.
fn name_of(loaded: &LoadedLints) -> String {
    assert_eq!(loaded.pack.crate_lints.len(), 1);
    loaded.pack.crate_lints[0].name().to_string()
}

/// Load, read the name, unload. The library is dropped before the next load of
/// the same path because the dynamic loader answers a second `dlopen` of a path
/// it still has mapped with the mapping it has, whatever the file at the path
/// now is. One `mock` run loads once, so that never arises there; here it would
/// make the test measure the loader.
fn name_loaded(cache: &Path, mock: &Path) -> Result<String, String> {
    load_of(cache, mock).map(|l| name_of(&l))
}

#[test]
#[ignore = "runs cargo build; run with --include-ignored"]
fn worktrees_with_different_lints_each_load_their_own() {
    let p = pair("shared");

    // In turn, each time the other's build is what sits in the store.
    for (mock, want) in [
        (&p.a, "lint-from-a"),
        (&p.b, "lint-from-b"),
        (&p.a, "lint-from-a"),
        (&p.b, "lint-from-b"),
    ] {
        assert_eq!(name_loaded(&p.cache, mock).unwrap(), want, "in turn");
    }

    // At once, with the window between writing the crate and building it held
    // open so that a missing lock is a certain failure and not a lucky one.
    knobs::set(&p.cache, false, Duration::from_millis(1500));
    let results: Vec<(String, Result<String, String>)> = std::thread::scope(|s| {
        let handles: Vec<_> = [
            (&p.a, "lint-from-a"),
            (&p.b, "lint-from-b"),
            (&p.a, "lint-from-a"),
            (&p.b, "lint-from-b"),
        ]
        .into_iter()
        .map(|(mock, want)| {
            let cache = &p.cache;
            (want.to_string(), s.spawn(move || name_loaded(cache, mock)))
        })
        .collect();
        handles
            .into_iter()
            .map(|(want, h)| (want, h.join().unwrap()))
            .collect()
    });
    for (want, got) in results {
        assert_eq!(got.as_deref(), Ok(want.as_str()), "at once");
    }

    // The store holds one crate for the two, which is the sharing.
    let keys = std::fs::read_dir(&p.cache)
        .unwrap()
        .flatten()
        .filter(|e| is_key_name(&e.file_name().to_string_lossy()))
        .count();
    assert_eq!(keys, 1, "two worktrees of one repo are one key");
}

#[test]
#[ignore = "runs cargo build; run with --include-ignored"]
fn without_the_lock_the_same_race_loads_the_wrong_lint() {
    // The negative control for the case above: the same two worktrees at once,
    // the same open window, and no lock. A peer rewrites the crate between this
    // run's write and its build, so a run builds and loads the other's lints, or
    // meets a half-written file and fails. If this passes with both right, the
    // case above proves nothing about the lock.
    let p = pair("unlocked");
    // Warm the dependency graph under the lock, with a lint of neither side, so the race below
    // is about the lint crate and not about two cold builds queueing on cargo, and both sides
    // are cold identities: a kept library for either would answer without a build to race.
    assert_eq!(name_loaded(&p.cache, &p.warm).unwrap(), "lint-warm");

    knobs::set(&p.cache, true, Duration::from_millis(1500));
    let results: Vec<(&str, Result<String, String>)> = std::thread::scope(|s| {
        let handles: Vec<_> = [(&p.a, "lint-from-a"), (&p.b, "lint-from-b")]
            .into_iter()
            .map(|(mock, want)| {
                let cache = &p.cache;
                (want, s.spawn(move || name_loaded(cache, mock)))
            })
            .collect();
        handles
            .into_iter()
            .map(|(want, h)| (want, h.join().unwrap()))
            .collect()
    });
    let all_right = results
        .iter()
        .all(|(want, got)| got.as_deref() == Ok(*want));
    assert!(
        !all_right,
        "with no lock both runs got their own lint, so the race this guards is not being run: {results:?}"
    );
}

/// The key directory of the one crate `cache` holds.
fn the_key_dir(cache: &Path) -> PathBuf {
    let mut keys: Vec<PathBuf> = std::fs::read_dir(cache)
        .unwrap()
        .flatten()
        .filter(|e| is_key_name(&e.file_name().to_string_lossy()))
        .map(|e| e.path())
        .collect();
    assert_eq!(keys.len(), 1, "one key in the store: {keys:?}");
    keys.pop().unwrap()
}

/// The claim of the copy, run for real on a crate of no dependencies: while a peer holds the key
/// directory and rewrites the shared crate to a failing test, the tests of the copy run, hold no
/// lock of their own, and pass. The control is the same run over the shared crate itself, which
/// fails on what the peer wrote, so the peer's write is real and the copy is what keeps it out.
#[test]
fn a_test_of_the_copy_holds_no_lock_while_a_peer_holds_the_key_directory() {
    use std::sync::mpsc;

    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let gen_dir = tmp.path().join("shared").join("k");
    std::fs::create_dir_all(gen_dir.join("src")).unwrap();
    std::fs::write(
        gen_dir.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"mockspace-lints-k\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n",
    )
    .unwrap();
    std::fs::write(
        gen_dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"mockspace-lints-k\"\nversion = \"0.0.0\"\n",
    )
    .unwrap();
    std::fs::write(
        gen_dir.join("src").join("lib.rs"),
        "#[test]\nfn the_first_worktrees_lint_passes() {}\n",
    )
    .unwrap();
    let mock = tmp.path().join("one").join("mock");
    let copy = crate::custom_lints::copy::write_copy(&gen_dir, &mock)
        .unwrap()
        .unwrap();
    let target = tmp.path().join("target");

    // the peer: holds the key directory and writes its own lint into the shared crate
    let peer = lock_dir(&gen_dir).unwrap();
    std::fs::write(
        gen_dir.join("src").join("lib.rs"),
        "#[test]\nfn the_peers_lint_fails() {\n    panic!(\"the peer's lint\");\n}\n",
    )
    .unwrap();

    let (done, passed) = mpsc::channel();
    {
        let (copy, target) = (copy.clone(), target.clone());
        std::thread::spawn(move || {
            let _ = done.send(crate::entry::test_lints::run_copy(
                &copy,
                Some(&target),
                &[],
                &mut std::io::stderr(),
            ));
        });
    }
    let got = passed.recv_timeout(Duration::from_secs(600));
    drop(peer);
    assert_eq!(
        got,
        Ok(crate::entry::test_lints::Ran::Passed),
        "the tests of the copy ran and passed while the peer held the directory"
    );

    assert_eq!(
        crate::entry::test_lints::run_copy(&gen_dir, Some(&target), &[], &mut std::io::stderr()),
        crate::entry::test_lints::Ran::Failed,
        "the control: the shared crate holds the peer's failing test, so a run reading it fails"
    );
}

/// The other half, which `a_test_of_the_copy_holds_no_lock_while_a_peer_holds_the_key_directory`
/// needs to mean something: a verb's own load takes the key directory's lock, so while a peer holds
/// it the load neither finishes nor takes the directory's owner record, and it does both once the
/// peer lets go.
#[test]
fn a_verbs_own_load_waits_on_a_peers_hold() {
    use std::sync::mpsc;

    let p = pair("waits");
    assert_eq!(name_loaded(&p.cache, &p.a).unwrap(), "lint-from-a");
    let key = the_key_dir(&p.cache);
    let owner_of_a = std::fs::read_to_string(key.join(OWNER)).unwrap();

    // Where the load writes its copy, a probe asks for the key directory's lock from a thread of
    // its own: it is to wait, since the copy is written in the hold. A copy written after the
    // release lets the probe through at once.
    let (probed, probe) = mpsc::channel::<bool>();
    {
        let (key, probed) = (key.clone(), std::sync::Mutex::new(probed));
        knobs::at_copy(&p.cache, move || {
            let (took, taken) = mpsc::channel();
            let key = key.clone();
            std::thread::spawn(move || {
                let _held = lock_dir(&key).unwrap();
                let _ = took.send(());
            });
            let held = taken.recv_timeout(Duration::from_secs(2)).is_err();
            let _ = probed.lock().unwrap().send(held);
        });
    }

    let (done, loaded) = mpsc::channel();
    std::thread::scope(|s| {
        let peer = lock_dir(&key).unwrap();
        let (cache, b) = (&p.cache, &p.b);
        s.spawn(move || {
            let _ = done.send(name_loaded(cache, b));
        });
        assert!(
            loaded.recv_timeout(Duration::from_secs(4)).is_err(),
            "the load finished while a peer held the key directory"
        );
        assert_eq!(
            std::fs::read_to_string(key.join(OWNER)).unwrap(),
            owner_of_a,
            "the load wrote the key directory while a peer held it"
        );
        drop(peer);
        assert_eq!(
            loaded.recv_timeout(Duration::from_secs(900)),
            Ok(Ok("lint-from-b".to_string())),
            "the load goes on once the peer lets go"
        );
    });
    assert_ne!(
        std::fs::read_to_string(key.join(OWNER)).unwrap(),
        owner_of_a
    );
    assert_eq!(
        probe.try_iter().collect::<Vec<_>>().last(),
        Some(&true),
        "the copy was written with the key directory's lock let go"
    );
    // The copy the load wrote names its own lint files and none of the other worktree's.
    let copied = std::fs::read_to_string(
        crate::custom_lints::copy::copy_dir(&p.b)
            .join("src")
            .join("lib.rs"),
    )
    .unwrap();
    assert!(
        copied.contains("lint_from_b") && !copied.contains("lint_from_a"),
        "{copied}"
    );
}
