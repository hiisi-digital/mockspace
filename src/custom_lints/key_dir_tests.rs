use std::path::{Path, PathBuf};

use super::KeyDir;
use crate::config::Config;
use crate::custom_lints::Content;
use crate::custom_lints::store::support::{git, head, resolved_source};

fn no_remote(_: &str, _: &str) -> Result<String, String> {
    panic!("no pack is declared, so no branch tip is asked for")
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository at `repo` with a `dev` branch whose first commit's library is `lib`, and its url.
fn dep_repo(repo: &Path, lib: &str) -> (String, String) {
    std::fs::create_dir_all(repo).unwrap();
    git(repo, &["init", "-q", "-b", "dev"]);
    write(
        &repo.join("Cargo.toml"),
        "[package]\nname = \"dep\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"lib.rs\"\n",
    );
    let first = commit_dep(repo, lib);
    (first, format!("file://{}", repo.display()))
}

/// A commit on the `dev` branch of the repository at `repo` whose library is `lib`.
fn commit_dep(repo: &Path, lib: &str) -> String {
    write(&repo.join("lib.rs"), lib);
    git(repo, &["add", "Cargo.toml", "lib.rs"]);
    git(repo, &["commit", "-q", "-m", lib]);
    head(repo)
}

/// A `mockspace-lint-rules` at `dir` taking `dep` by the `dev` branch of `url` and calling its
/// `call`, as the engine's lint-rules and a pack take the engine's repository by branch. The
/// dependency spec of it, as the launcher hands one to the engine.
fn lint_rules(dir: &Path, url: &str, call: &str) -> String {
    write(
        &dir.join("Cargo.toml"),
        &format!(
            "[package]\nname = \"mockspace-lint-rules\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
             [lib]\npath = \"lib.rs\"\n\n[dependencies]\ndep = {{ git = \"{url}\", branch = \"dev\" }}\n"
        ),
    );
    write(
        &dir.join("lib.rs"),
        &format!("pub fn call() {{ dep::{call}() }}\n"),
    );
    format!(
        "{{ package = \"mockspace-lint-rules\", path = {} }}",
        mockspace_manifest::toml_text::basic_string(&dir.display().to_string())
    )
}

/// A consumer repository under `tmp` with a remote and a `mockspace.toml`, its config, and the
/// content of a build that declares no lint, pack or tool.
fn consumer(tmp: &Path) -> (PathBuf, Config, Content) {
    let root = tmp.join("consumer");
    std::fs::create_dir_all(root.join("mock")).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &[
        "remote",
        "add",
        "origin",
        "ssh://git@example.invalid/o/key-dir.git",
    ]);
    write(
        &root.join("mock").join("mockspace.toml"),
        "project_name = \"probe\"\n",
    );
    let cfg = Config::from_dir(&root.join("mock"));
    let content = Content {
        lints_dir:  root.join("mock").join("lints"),
        lint_files: Vec::new(),
        packs:      Vec::new(),
        tools:      Vec::new(),
    };
    (root, cfg, content)
}

/// The planted state is what a run at one revision leaves: its key directory with the lock cargo
/// wrote there, pinning a branch dependency at its tip of that moment. The branch then moves, and
/// the next revision of the engine's lint-rules needs what only the new tip has. A run at that
/// revision must build against a resolution of its own pins, so the branch resolves where it is now.
/// The consumer has no lock of its own. Every source is a local path or a local repository.
#[test]
fn a_moved_revision_builds_against_no_lock_from_the_revision_before() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let (first, url) = dep_repo(&tmp.path().join("dep"), "pub fn old() {}\n");
    let before = lint_rules(&tmp.path().join("lint-rules-before"), &url, "old");
    let after = lint_rules(&tmp.path().join("lint-rules-after"), &url, "new");
    let (_root, cfg, content) = consumer(tmp.path());
    let base = tmp.path().join("store");

    let planted = KeyDir::write(&base, &cfg, &content, &before, None, &no_remote)
        .unwrap()
        .dir;
    let pinned = resolved_source(tmp.path(), &planted, "dep");
    assert!(
        pinned.ends_with(&first),
        "the control: the revision before resolves the branch at its first commit: {pinned}"
    );
    assert!(
        planted.join("Cargo.lock").is_file(),
        "the control: the run before leaves a lock"
    );

    let second = commit_dep(
        &tmp.path().join("dep"),
        "pub fn old() {}\npub fn new() {}\n",
    );
    let next = KeyDir::write(&base, &cfg, &content, &after, None, &no_remote).unwrap();
    let resolved = resolved_source(tmp.path(), &next.dir, "dep");
    assert!(
        resolved.ends_with(&second),
        "a run at the next revision resolved the branch at {resolved}, where the lock of the revision \
         before pinned it ({first}), not at its tip ({second})"
    );
}

/// A limit of the key directory: a new one starts from the consumer's lock, so a branch package
/// that lock pins stays at the consumer's pin in the directory of a moved revision, though the tip
/// has moved past it and the new revision calls what only the tip has. A build there would fail in
/// that revision's own code. The consumer's lock is the one cargo writes for its mock workspace
/// taking the same branch. Every source is a local path or a local repository.
#[test]
fn a_moved_revision_still_starts_from_the_branch_pin_of_the_consumers_lock() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let (first, url) = dep_repo(&tmp.path().join("dep"), "pub fn old() {}\n");
    let before = lint_rules(&tmp.path().join("lint-rules-before"), &url, "old");
    let after = lint_rules(&tmp.path().join("lint-rules-after"), &url, "new");
    let (root, cfg, content) = consumer(tmp.path());
    write(
        &root.join("mock").join("Cargo.toml"),
        &format!(
            "[workspace]\n\n[package]\nname = \"probe-mock\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
             [lib]\npath = \"lib.rs\"\n\n[dependencies]\ndep = {{ git = \"{url}\", branch = \"dev\" }}\n"
        ),
    );
    write(&root.join("mock").join("lib.rs"), "");
    let consumers = resolved_source(tmp.path(), &root.join("mock"), "dep");
    assert!(
        consumers.ends_with(&first) && root.join("mock").join("Cargo.lock").is_file(),
        "the control: the consumer's lock pins the branch at its first commit: {consumers}"
    );
    let base = tmp.path().join("store");

    let planted = KeyDir::write(&base, &cfg, &content, &before, None, &no_remote)
        .unwrap()
        .dir;
    let pinned = resolved_source(tmp.path(), &planted, "dep");
    assert!(
        pinned.ends_with(&first),
        "the control: the revision before resolves the branch at the consumer's pin: {pinned}"
    );

    let second = commit_dep(
        &tmp.path().join("dep"),
        "pub fn old() {}\npub fn new() {}\n",
    );
    let next = KeyDir::write(&base, &cfg, &content, &after, None, &no_remote).unwrap();
    assert_ne!(
        next.dir, planted,
        "the control: a moved revision is another key directory"
    );
    let resolved = resolved_source(tmp.path(), &next.dir, "dep");
    assert!(
        resolved.ends_with(&first),
        "the directory of the moved revision resolved the branch at {resolved}, not at the pin of the \
         consumer's lock ({first}); the tip is {second}"
    );
}
