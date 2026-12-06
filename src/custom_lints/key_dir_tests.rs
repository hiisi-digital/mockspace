use std::path::Path;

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

/// The planted state is what a run at one revision leaves: its key directory with the lock cargo
/// wrote there, pinning a branch dependency at its tip of that moment. The branch then moves, and
/// the next revision of the engine's lint-rules needs what only the new tip has. A run at that
/// revision must build against a resolution of its own pins, so the branch resolves where it is now.
/// Every source is a local path or a local repository.
#[test]
fn a_moved_revision_builds_against_no_lock_from_the_revision_before() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = tmp.path().join("dep");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "dev"]);
    write(
        &repo.join("Cargo.toml"),
        "[package]\nname = \"dep\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"lib.rs\"\n",
    );
    let first = commit_dep(&repo, "pub fn old() {}\n");
    let url = format!("file://{}", repo.display());
    let before = lint_rules(&tmp.path().join("lint-rules-before"), &url, "old");
    let after = lint_rules(&tmp.path().join("lint-rules-after"), &url, "new");

    let root = tmp.path().join("consumer");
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
    let base = tmp.path().join("store");

    let planted = KeyDir::write(&base, &cfg, &content, &before, None, &no_remote)
        .unwrap()
        .dir;
    let pinned = resolved_source(&planted, "dep");
    assert!(
        pinned.ends_with(&first),
        "the control: the revision before resolves the branch at its first commit: {pinned}"
    );
    assert!(
        planted.join("Cargo.lock").is_file(),
        "the control: the run before leaves a lock"
    );

    let second = commit_dep(&repo, "pub fn old() {}\npub fn new() {}\n");
    let next = KeyDir::write(&base, &cfg, &content, &after, None, &no_remote).unwrap();
    let resolved = resolved_source(&next.dir, "dep");
    assert!(
        resolved.ends_with(&second),
        "a run at the next revision resolved the branch at {resolved}, where the lock of the revision \
         before pinned it ({first}), not at its tip ({second})"
    );
}
