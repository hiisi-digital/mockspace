//! What the tests of the store's parts have in common: a git command that cannot fail quietly, the
//! commit a repository is at, and a consumer clone with a second worktree.

use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn git(dir: &Path, args: &[&str]) {
    git_out(dir, args);
}

/// The commit `dir`'s `HEAD` is at.
pub(crate) fn head(dir: &Path) -> String {
    git_out(dir, &["rev-parse", "HEAD"])
}

/// The source cargo resolves the package `name` to for the crate at `dir`, asked of `cargo
/// metadata`, which writes the crate's lock as it resolves.
///
/// Cargo's home is `cargo-home` under `tmp`, the calling test's temporary directory, so what cargo
/// fetches from a local repository is written there and goes with it, and never into the cargo home
/// of the machine the test runs on.
pub(crate) fn resolved_source(tmp: &Path, dir: &Path, name: &str) -> String {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .env("CARGO_HOME", tmp.join("cargo-home"))
        .output()
        .expect("cargo runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let members =
        crate::custom_lints::identity::members_from_metadata(&json, &dir.join("Cargo.toml"))
            .unwrap();
    members
        .into_iter()
        .find(|m| m.name == name)
        .and_then(|m| m.source)
        .unwrap_or_else(|| panic!("`{name}` resolves to no source"))
}

fn git_out(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A consumer clone with a remote, and a second worktree of it.
pub(super) struct Consumer {
    pub(super) _tmp:  tempfile::TempDir,
    pub(super) main:  PathBuf,
    pub(super) other: PathBuf,
}

pub(super) fn consumer(remote: &str) -> Consumer {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let main = tmp.path().join("clone");
    std::fs::create_dir_all(main.join("mock")).unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["remote", "add", "origin", remote]);
    std::fs::write(main.join("mock").join("keep"), "").unwrap();
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "one"]);
    let other = tmp.path().join("wt").join("elsewhere");
    git(&main, &[
        "worktree",
        "add",
        "-q",
        other.to_str().unwrap(),
        "-b",
        "other",
    ]);
    Consumer {
        _tmp: tmp,
        main,
        other,
    }
}
