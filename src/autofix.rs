//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Pre-commit auto-formatting and clippy-fix, scoped to the staged files.
//!
//! When a commit is being made, the fixers touch **only the files being
//! committed**, the lint-staged / prettier + eslint pre-commit model. Nothing
//! outside the commit changes, so no unrelated file is rewritten and then
//! blocked by the design-round phase gate.
//!
//! - `auto_fmt` runs `rustfmt` on the staged `.rs` files (those that still
//!   exist; a staged deletion is skipped), each by its path with `skip_children`, so the files a
//!   staged one declares with `mod` are not formatted with it and the configuration that keys on
//!   a path (`ignore`, `format_generated_files`) applies. rustfmt resolves
//!   `rustfmt.toml` by walking the directory tree upward from the file's
//!   directory, so a repo-root config governs `mock/` sources too. The edition comes from that config as well, and assumes 2015
//!   where no config up the tree declares one, so it is read off each file's own
//!   package manifest and passed instead, with the files grouped by it. Passing
//!   it overrides the config, which is what makes the answer the same in a repo
//!   that declares one and a repo that does not.
//! - `auto_clippy_fix` is crate-level (clippy cannot target single files), so it
//!   runs `cargo clippy --fix` in each changed package, then **reverts** any file
//!   clippy touched that is not part of the commit and was not already dirty.
//!   Only the staged files keep their fixes; a pristine sibling clippy happened
//!   to rewrite is restored. A sibling that was already dirty (the user's own
//!   in-flight edit) is left alone and surfaced, never clobbered. A staged `.rs` file that is
//!   also dirty keeps its working bytes: they are kept before clippy runs and written back
//!   after it where clippy changed them.
//!
//! clippy runs first and rustfmt after it, so a rewrite clippy makes is
//! formatted before the commit records it.
//!
//! The fixers use whatever config the repo already has (`rustfmt.toml`, the
//! `#![warn(clippy::…)]` crate attributes); this module never imposes a style.
//!
//! Best-effort by design: a fixer that fails (rustfmt on unparseable source,
//! clippy on code that does not compile yet) is logged and skipped, never
//! blocking the commit. The lint gate that runs afterwards is the real bar.
//!
//! A clone turns either off for itself with `git config mockspace.autoFmt
//! false` or `git config mockspace.autoClippyFix false`, which beats the file.
//!
//! Opt out per-repo via `mockspace.toml`: `auto_fmt = false` /
//! `auto_clippy_fix = false` (both default true).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Run the configured pre-commit fixers. `repo_root` is the repository top
/// level (the git work-tree root). Returns human-readable action lines for the
/// caller to log. A no-op (and empty result) when both flags are off or nothing
/// is staged.
pub fn run(repo_root: &Path, auto_fmt: bool, auto_clippy_fix: bool) -> Vec<String> {
    let mut actions = Vec::new();
    if !auto_fmt && !auto_clippy_fix {
        return actions;
    }

    let staged = authored(
        git_lines(repo_root, &["diff", "--cached", "--name-only"]),
        &taken_from_the_merged_side(repo_root),
    );
    if staged.is_empty() {
        return actions;
    }
    let staged_set: BTreeSet<PathBuf> = staged.iter().cloned().collect();
    // Files already dirty before the fixers ran. Two uses: they must not be
    // re-staged (a `git add -p` partial would sweep in withheld edits), and a
    // clippy rewrite of one is the user's concern, never reverted.
    let pre_dirty: BTreeSet<PathBuf> = git_lines(repo_root, &["diff", "--name-only"])
        .into_iter()
        .collect();

    // auto_clippy_fix: crate-level, so run per changed package then revert any
    // file clippy touched that is not staged and was not already dirty.
    let (safe_to_restage, partially_staged) = partition_restage(&staged, &pre_dirty);
    if auto_clippy_fix {
        let pkgs = changed_package_dirs(&staged, repo_root, |p| p.is_file());
        // clippy rewrites the working copy of a file staged in part as it does any other, and
        // that copy holds edits the commit does not carry. Its bytes are kept and put back.
        let kept = keep_working_bytes(repo_root, &partially_staged);
        let mut ran = false;
        for pkg in &pkgs {
            ran |= run_cargo(pkg, &["clippy", "--fix", "--allow-dirty", "--allow-staged"]);
        }
        put_back_working_bytes(repo_root, &kept);
        if ran {
            let post_dirty: BTreeSet<PathBuf> = git_lines(repo_root, &["diff", "--name-only"])
                .into_iter()
                .collect();
            let spurious = spurious_files(&post_dirty, &staged_set, &pre_dirty);
            let reverted = revert(repo_root, &spurious);
            actions.push(format!(
                "auto_clippy_fix: cargo clippy --fix ({} package(s)); reverted {reverted} unrelated file(s)",
                pkgs.len()
            ));
        }
    }

    // auto_fmt, after clippy so that what clippy rewrote is formatted too:
    // rustfmt ONLY the staged .rs files that still exist on disk,
    // grouped by the edition of the package each belongs to. Bare `rustfmt`
    // assumes 2015 and refuses anything newer, so the edition is not optional.
    // A file staged in part holds edits the commit does not carry. Formatting it would rewrite
    // those along with the staged ones, and re-staging it would sweep them in, so the formatter
    // is not given it.
    if auto_fmt {
        let files: Vec<PathBuf> = safe_to_restage
            .iter()
            .filter(|p| p.extension().map(|e| e == "rs").unwrap_or(false))
            .filter(|p| repo_root.join(p).is_file())
            .cloned()
            .collect();
        if !files.is_empty() {
            let mut done = 0usize;
            let mut refused: Vec<(PathBuf, String)> = Vec::new();
            for (edition, group) in by_edition(&files, repo_root, |p| p.is_file()) {
                match run_rustfmt(repo_root, &group, edition.as_deref()) {
                    Ok(()) => done += group.len(),
                    Err(these) => {
                        done += group.len() - these.len();
                        refused.extend(these);
                    },
                }
            }
            if !refused.is_empty() {
                let each: Vec<String> = refused
                    .iter()
                    .map(|(file, why)| format!("{}: {why}", file.display()))
                    .collect();
                actions.push(format!(
                    "auto_fmt: {} file(s) refused by rustfmt and left as they were: {}",
                    refused.len(),
                    each.join("; ")
                ));
            }
            if done > 0 {
                actions.push(format!("auto_fmt: rustfmt {done} staged file(s)"));
            }
        }
    }

    // Re-stage the safe set: staged files (with no pre-existing unstaged edit)
    // the fixers may have rewritten, so the fixed content is what the commit
    // records. Partially-staged files are left as-is to preserve `git add -p`.
    let restaged = restage(repo_root, &safe_to_restage);
    if restaged > 0 {
        actions.push(format!("re-staged {restaged} file(s) after fixers"));
    }
    if !partially_staged.is_empty() {
        let names: Vec<String> = partially_staged
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        actions.push(format!(
            "auto-fix: {} partially-staged file(s) not formatted and not re-staged, the commit \
             records them as staged: {}",
            partially_staged.len(),
            names.join(", ")
        ));
    }
    actions
}

/// The working bytes of each of these `.rs` files, as they stand now. A file that cannot be read
/// is not kept, and so is not put back.
fn keep_working_bytes(repo_root: &Path, files: &[PathBuf]) -> Vec<(PathBuf, Vec<u8>)> {
    files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .filter_map(|p| Some((p.clone(), std::fs::read(repo_root.join(p)).ok()?)))
        .collect()
}

/// Write each kept file back where its working bytes are no longer the kept ones.
fn put_back_working_bytes(repo_root: &Path, kept: &[(PathBuf, Vec<u8>)]) {
    for (file, bytes) in kept {
        let path = repo_root.join(file);
        if std::fs::read(&path).ok().as_ref() != Some(bytes) {
            let _ = std::fs::write(&path, bytes);
        }
    }
}

/// Files a fixer dirtied that are neither part of the commit nor previously
/// dirty: the pristine siblings clippy rewrote, which must be reverted so only
/// the staged files change. Pure over the three sets for testability.
fn spurious_files(
    post_dirty: &BTreeSet<PathBuf>,
    staged: &BTreeSet<PathBuf>,
    pre_dirty: &BTreeSet<PathBuf>,
) -> Vec<PathBuf> {
    post_dirty
        .iter()
        .filter(|f| !staged.contains(*f) && !pre_dirty.contains(*f))
        .cloned()
        .collect()
}

/// Split staged files into the set safe to re-stage (no unstaged component, so
/// re-adding records only the fixer's change) and the partially-staged set
/// (also has unstaged edits, so re-adding would sweep in withheld content). The
/// partial set is left untouched to preserve `git add -p` intent.
fn partition_restage(
    staged: &[PathBuf],
    unstaged: &BTreeSet<PathBuf>,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut safe = Vec::new();
    let mut partial = Vec::new();
    for f in staged {
        if unstaged.contains(f) {
            partial.push(f.clone());
        } else {
            safe.push(f.clone());
        }
    }
    (safe, partial)
}

/// The unique package directories the staged Rust files belong to; a staged file
/// that is not Rust names no package, since the fixer has nothing to change in it.
/// Each Rust file resolves to its nearest ancestor directory holding a `Cargo.toml` (per
/// `has_manifest`), bounded at `repo_root`. Running a bare `cargo fmt` /
/// `cargo clippy --fix` there scopes the fixer to that one package, so the cost
/// is proportional to the change rather than the whole workspace. Files under no
/// manifest are dropped. Pure over `has_manifest` so the walk is unit-testable
/// without a filesystem.
fn changed_package_dirs(
    staged: &[PathBuf],
    repo_root: &Path,
    has_manifest: impl Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
    // Only a Rust file is something `clippy --fix` can change. A registry row, a document
    // or a manifest walks up to the workspace root all the same, and that sent the fixer
    // over every crate of it for a commit with no Rust in it.
    for rel_file in staged
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
    {
        let abs = repo_root.join(rel_file);
        if let Some(dir) = package_dir_of(&abs, repo_root, &has_manifest) {
            dirs.insert(dir);
        }
    }
    dirs.into_iter().collect()
}

/// Walk up from a file to the nearest ancestor directory containing a
/// `Cargo.toml`, bounded at (and including) `repo_root`. `None` when no ancestor
/// up to the root has one.
fn package_dir_of(
    file_abs: &Path,
    repo_root: &Path,
    has_manifest: &impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let mut dir = file_abs.parent()?;
    loop {
        if has_manifest(&dir.join("Cargo.toml")) {
            return Some(dir.to_path_buf());
        }
        if dir == repo_root {
            return None;
        }
        dir = dir.parent()?;
    }
}

/// Run `cargo <args>` in `root`, discarding output. `true` on exit status 0.
fn run_cargo(root: &Path, args: &[&str]) -> bool {
    Command::new("cargo")
        .args(args)
        .current_dir(root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Run `rustfmt` over one edition's worth of files, saying why on a failure.
///
/// The edition is passed rather than left to rustfmt. Invoked directly it takes
/// the edition from a `rustfmt.toml` in scope, and assumes 2015 where no config
/// up the tree declares one, which is a parse error on anything newer. Passing
/// it is what makes the answer the same either way, since the flag overrides the
/// config.
///
/// So the repository this runs in decides whether it was ever broken, and the
/// one it ships from is not the one that reports it: a `rustfmt.toml` declaring
/// `style_edition` and not `edition` reads as configured and answers nothing to
/// this question, which is the shape a consumer was found in.
///
/// `cargo fmt` reads the edition off the manifest; this does not go through
/// cargo, so it reads it off the manifest itself.
///
/// stderr is captured rather than discarded, and its first line becomes the
/// reason. A fixer that fails silently is one nobody fixes: the message was
/// "rustfmt failed" for as long as it took to notice, and what it had been
/// saying the whole time named the edition.
///
/// Every file is tried, and each refusal is returned with the file it is about and the first
/// line of what rustfmt said, in the order the files were given.
fn run_rustfmt(
    repo_root: &Path,
    files: &[PathBuf],
    edition: Option<&str>,
) -> Result<(), Vec<(PathBuf, String)>> {
    let refused: Vec<(PathBuf, String)> = files
        .iter()
        .filter_map(|file| {
            format_one(&repo_root.join(file), edition)
                .err()
                .map(|why| (file.clone(), why))
        })
        .collect();
    if refused.is_empty() { Ok(()) } else { Err(refused) }
}

/// Format one file, and only that file.
///
/// `rustfmt` given a path formats the files that path declares with `mod` as well, so a staged
/// `mod.rs` or `lib.rs` rewrapped every child module beside it and the commit carried none of
/// them. `skip_children` leaves them be: a declared module is neither read nor written, so one
/// that is missing or does not parse is no fault of the file. The file is given by its path, not
/// by its text on the standard input, because the repository's own configuration keys on the
/// path: `ignore` and `format_generated_files = false` leave a file alone only where rustfmt
/// knows which file it is. rustfmt writes the file only where the formatting differs.
fn format_one(file: &Path, edition: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new("rustfmt");
    cmd.args(["--quiet", "--config", "skip_children=true"]);
    if let Some(edition) = edition {
        cmd.arg("--edition").arg(edition);
    }
    let out = cmd
        .arg(file)
        .current_dir(file.parent().unwrap_or(Path::new(".")))
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(why
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("no diagnostic")
            .trim()
            .to_string());
    }
    Ok(())
}

/// The staged files grouped by the edition of the package each sits in.
///
/// `None` is the group for a file no manifest claims, which keeps rustfmt's own
/// default rather than inventing one. A repository is usually one edition, so
/// this is usually one group and one invocation.
fn by_edition(
    files: &[PathBuf],
    repo_root: &Path,
    has_manifest: impl Fn(&Path) -> bool,
) -> Vec<(Option<String>, Vec<PathBuf>)> {
    let mut groups: BTreeMap<Option<String>, Vec<PathBuf>> = BTreeMap::new();
    for file in files {
        let abs = repo_root.join(file);
        let edition = package_dir_of(&abs, repo_root, &has_manifest)
            .and_then(|dir| edition_of(&dir, repo_root));
        groups.entry(edition).or_default().push(file.clone());
    }
    groups.into_iter().collect()
}

/// The edition a package declares, following `edition.workspace = true` up to
/// the workspace root that answers it.
///
/// Read with a string search rather than a TOML parse, because the answer is
/// wanted for a `rustfmt` flag and a manifest that does not parse is a problem
/// the build reports far more clearly than this would.
fn edition_of(package_dir: &Path, repo_root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(package_dir.join("Cargo.toml")).ok()?;
    if let Some(edition) = quoted_after(&text, "edition") {
        return Some(edition);
    }
    // `edition.workspace = true`, or `edition = { workspace = true }`. Either
    // way the answer is the workspace root's, which is the nearest ancestor
    // manifest carrying a `[workspace.package]`.
    if !text.contains("edition") {
        return None;
    }
    let mut dir = package_dir.parent()?;
    loop {
        if let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml"))
            && text.contains("[workspace.package]")
            && let Some(edition) = quoted_after(&text, "edition")
        {
            return Some(edition);
        }
        if dir == repo_root {
            return None;
        }
        dir = dir.parent()?;
    }
}

/// The quoted value of `<key> = "..."`, ignoring a commented-out line.
fn quoted_after(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix('"') else {
            continue;
        };
        let end = rest.find('"')?;
        return Some(rest[.. end].to_string());
    }
    None
}

/// `git checkout -- <files>` to restore working-tree files to their staged/HEAD
/// content. Returns the count restored.
fn revert(repo_root: &Path, files: &[PathBuf]) -> usize {
    let mut n = 0;
    for f in files {
        let ok = Command::new("git")
            .arg("checkout")
            .arg("--")
            .arg(f)
            .current_dir(repo_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            n += 1;
        }
    }
    n
}

/// `git add` the given repo-relative paths. Returns the count added.
fn restage(repo_root: &Path, files: &[PathBuf]) -> usize {
    let mut n = 0;
    for f in files {
        let ok = Command::new("git")
            .arg("add")
            .arg("--")
            .arg(f)
            .current_dir(repo_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            n += 1;
        }
    }
    n
}

/// The staged files a merge in progress took whole from one of the sides it
/// brings in, every line of `MERGE_HEAD` (an octopus names several), empty
/// outside a merge. A file staged as `HEAD` has it is not staged at all, so
/// between them every file taken whole from a parent is named. Such a file is
/// that parent's commit: reformatting it makes the merge commit author a change
/// nobody wrote, which a phase gate judging a merge by what it adds beyond its
/// parents then refuses.
fn taken_from_the_merged_side(repo_root: &Path) -> BTreeSet<PathBuf> {
    let Some(file) = git_lines(repo_root, &["rev-parse", "--git-path", "MERGE_HEAD"]).pop() else {
        return BTreeSet::new();
    };
    let Ok(heads) = std::fs::read_to_string(repo_root.join(file)) else {
        return BTreeSet::new();
    };
    let staged = git_lines(repo_root, &["diff", "--cached", "--name-only"]);
    let mut taken = BTreeSet::new();
    for head in heads.lines().map(str::trim).filter(|h| !h.is_empty()) {
        let differs: BTreeSet<PathBuf> =
            git_lines(repo_root, &["diff", "--cached", "--name-only", head])
                .into_iter()
                .collect();
        taken.extend(staged.iter().filter(|p| !differs.contains(*p)).cloned());
    }
    taken
}

/// The staged files the fixers may touch: every one but those a merge took
/// whole from a parent.
fn authored(staged: Vec<PathBuf>, from_a_parent: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    staged
        .into_iter()
        .filter(|p| !from_a_parent.contains(p))
        .collect()
}

/// Run a git command in `repo_root` and return stdout as trimmed, non-empty,
/// path lines.
fn git_lines(repo_root: &Path, args: &[&str]) -> Vec<PathBuf> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output();
    match out {
        Ok(o) if o.status.success() => {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(PathBuf::from)
                .collect()
        },
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `has_manifest` predicate true for the given `Cargo.toml` paths.
    fn manifests(paths: &'static [&'static str]) -> impl Fn(&Path) -> bool {
        move |p: &Path| paths.contains(&p.to_str().unwrap())
    }

    #[test]
    fn package_dirs_dedupe_and_map_files_to_nearest_manifest() {
        let repo = Path::new("/repo");
        // Cargo.toml at the root (combined package+workspace) and at each member.
        let has = manifests(&[
            "/repo/Cargo.toml",
            "/repo/mock/crates/y/Cargo.toml",
            "/repo/mock/crates/x/Cargo.toml",
        ]);
        let staged = vec![
            PathBuf::from("src/lib.rs"),                // -> /repo
            PathBuf::from("src/entry/dispatch.rs"),     // -> /repo (dedup)
            PathBuf::from("mock/crates/y/src/main.rs"), // -> the y package
            PathBuf::from("mock/crates/x/src/lib.rs"),  // -> the x package
        ];
        let dirs = changed_package_dirs(&staged, repo, has);
        assert_eq!(dirs, vec![
            PathBuf::from("/repo"),
            PathBuf::from("/repo/mock/crates/x"),
            PathBuf::from("/repo/mock/crates/y"),
        ]);
    }

    #[test]
    fn member_maps_to_its_own_package_not_an_ancestor() {
        let repo = Path::new("/repo");
        // both the root and a member carry a Cargo.toml; a member file resolves
        // to the member package (nearest), so the fixer scopes to just it.
        let has = manifests(&["/repo/Cargo.toml", "/repo/mock/crates/z/Cargo.toml"]);
        let staged = vec![PathBuf::from("mock/crates/z/src/lib.rs")];
        assert_eq!(changed_package_dirs(&staged, repo, has), vec![
            PathBuf::from("/repo/mock/crates/z")
        ]);
    }

    #[test]
    fn a_registry_row_under_a_workspace_resolves_to_no_package() {
        let repo = Path::new("/repo");
        // `mock/Cargo.toml` is the workspace root every file under `mock/` walks up to, so a
        // staged registry row used to name it and `cargo clippy --fix` ran over every crate.
        let has = manifests(&["/repo/mock/Cargo.toml", "/repo/mock/crates/x/Cargo.toml"]);
        let staged = vec![
            PathBuf::from("mock/registry/ticket/items/a_ticket.toml"),
            PathBuf::from("docs/TICKET-MOVE.md"),
            PathBuf::from("mock/crates/x/Cargo.toml"),
        ];
        assert!(changed_package_dirs(&staged, repo, has).is_empty());
    }

    #[test]
    fn a_rust_file_beside_a_registry_row_resolves_to_its_own_package_only() {
        let repo = Path::new("/repo");
        let has = manifests(&["/repo/mock/Cargo.toml", "/repo/mock/crates/x/Cargo.toml"]);
        let staged = vec![
            PathBuf::from("mock/registry/ticket/items/a_ticket.toml"),
            PathBuf::from("mock/crates/x/src/lib.rs"),
        ];
        assert_eq!(changed_package_dirs(&staged, repo, has), vec![
            PathBuf::from("/repo/mock/crates/x")
        ]);
    }

    #[test]
    fn file_under_no_manifest_is_dropped() {
        let repo = Path::new("/repo");
        let has = manifests(&[]); // no Cargo.toml anywhere
        let staged = vec![PathBuf::from("README.md")];
        assert!(changed_package_dirs(&staged, repo, has).is_empty());
    }

    #[test]
    fn nearest_manifest_is_found_up_the_tree() {
        let repo = Path::new("/repo");
        let has = manifests(&["/repo/Cargo.toml"]);
        let staged = vec![PathBuf::from("deep/nested/file.rs")];
        assert_eq!(changed_package_dirs(&staged, repo, has), vec![
            PathBuf::from("/repo")
        ]);
    }

    #[test]
    fn partition_restage_excludes_partially_staged_files() {
        // `a.rs` and `c.rs` are cleanly staged; `b.rs` is staged AND has
        // unstaged edits (a `git add -p` partial). `b.rs` must NOT be re-staged,
        // or the commit would sweep in edits the user deliberately withheld.
        let staged = vec![PathBuf::from("a.rs"), PathBuf::from("b.rs"), PathBuf::from("c.rs")];
        let unstaged: BTreeSet<PathBuf> = [PathBuf::from("b.rs")].into_iter().collect();
        let (safe, partial) = partition_restage(&staged, &unstaged);
        assert_eq!(safe, vec![PathBuf::from("a.rs"), PathBuf::from("c.rs")]);
        assert_eq!(partial, vec![PathBuf::from("b.rs")]);
    }

    #[test]
    fn partition_restage_all_clean_when_no_unstaged() {
        let staged = vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")];
        let unstaged = BTreeSet::new();
        let (safe, partial) = partition_restage(&staged, &unstaged);
        assert_eq!(safe, staged);
        assert!(partial.is_empty());
    }

    #[test]
    fn spurious_is_dirtied_minus_staged_minus_predirty() {
        let set = |v: &[&str]| -> BTreeSet<PathBuf> { v.iter().map(PathBuf::from).collect() };
        // clippy dirtied a staged file, a pre-existing dirty sibling, and a
        // pristine sibling. Only the pristine sibling is spurious (to revert).
        let post = set(&["staged.rs", "already_dirty.rs", "pristine_sibling.rs"]);
        let staged = set(&["staged.rs"]);
        let pre = set(&["already_dirty.rs"]);
        assert_eq!(spurious_files(&post, &staged, &pre), vec![PathBuf::from(
            "pristine_sibling.rs"
        )]);
    }

    #[test]
    fn spurious_empty_when_only_staged_changed() {
        let set = |v: &[&str]| -> BTreeSet<PathBuf> { v.iter().map(PathBuf::from).collect() };
        let post = set(&["staged.rs"]);
        let staged = set(&["staged.rs"]);
        assert!(spurious_files(&post, &staged, &BTreeSet::new()).is_empty());
    }

    /// A manifest states its edition and it is read out.
    #[test]
    fn an_edition_is_read_off_the_manifest() {
        let dir = tmp("edition_plain");
        write(
            &dir,
            "Cargo.toml",
            "[package]\nname = \"x\"\nedition = \"2024\"\n",
        );
        assert_eq!(edition_of(&dir, &dir), Some("2024".to_string()));
    }

    /// A member inheriting the edition gets the workspace's answer.
    ///
    /// The shape every crate in this workspace has, so a lookup that stopped at
    /// the member would find nothing and fall back to 2015 for all of them,
    /// which is the failure this whole change is about.
    #[test]
    fn an_inherited_edition_comes_from_the_workspace_root() {
        let root = tmp("edition_inherited");
        write(
            &root,
            "Cargo.toml",
            "[workspace]\nmembers = [\"m\"]\n\n[workspace.package]\nedition = \"2021\"\n",
        );
        let member = root.join("m");
        std::fs::create_dir_all(&member).unwrap();
        write(
            &member,
            "Cargo.toml",
            "[package]\nname = \"m\"\nedition.workspace = true\n",
        );
        assert_eq!(edition_of(&member, &root), Some("2021".to_string()));
    }

    /// A manifest that says nothing about an edition gets no answer, rather
    /// than a guess.
    ///
    /// The negative control. Without it the two arms above would pass for an
    /// `edition_of` that returned a constant.
    #[test]
    fn a_manifest_with_no_edition_answers_nothing() {
        let dir = tmp("edition_absent");
        write(&dir, "Cargo.toml", "[package]\nname = \"x\"\n");
        assert_eq!(edition_of(&dir, &dir), None);
    }

    /// A commented-out edition is not one.
    #[test]
    fn a_commented_edition_is_not_read() {
        let dir = tmp("edition_commented");
        write(
            &dir,
            "Cargo.toml",
            "[package]\nname = \"x\"\n# edition = \"2015\"\nedition = \"2024\"\n",
        );
        assert_eq!(edition_of(&dir, &dir), Some("2024".to_string()));
    }

    /// Files from two packages are two invocations, one per edition.
    #[test]
    fn files_group_by_the_edition_of_the_package_they_sit_in() {
        let root = tmp("edition_groups");
        for (member, edition) in [("old", "2018"), ("new", "2024")] {
            let dir = root.join(member);
            std::fs::create_dir_all(dir.join("src")).unwrap();
            write(
                &dir,
                "Cargo.toml",
                &format!("[package]\nname = \"{member}\"\nedition = \"{edition}\"\n"),
            );
        }
        write(
            &root,
            "Cargo.toml",
            "[workspace]\nmembers = [\"old\", \"new\"]\n",
        );
        let files = vec![PathBuf::from("old/src/lib.rs"), PathBuf::from("new/src/lib.rs")];
        let groups = by_edition(&files, &root, |p| p.is_file());
        assert_eq!(groups, vec![
            (Some("2018".to_string()), vec![PathBuf::from(
                "old/src/lib.rs"
            )]),
            (Some("2024".to_string()), vec![PathBuf::from(
                "new/src/lib.rs"
            )]),
        ]);
    }

    /// Source rustfmt refuses is reported with what rustfmt said.
    ///
    /// The reason is the whole point of the change: the message was "rustfmt
    /// failed" for as long as it took anybody to notice, while the diagnostic
    /// underneath it named the edition every time.
    #[test]
    fn a_refusal_carries_the_reason() {
        let dir = tmp("rustfmt_refuses");
        // A let chain, which is 2024 and only 2024.
        write(
            &dir,
            "a.rs",
            "fn f(x: Option<u8>) { if let Some(n) = x && n > 0 { } }\n",
        );
        let files = vec![PathBuf::from("a.rs")];

        let Err(refused) = run_rustfmt(&dir, &files, Some("2015")) else {
            panic!("rustfmt accepted a let chain at edition 2015");
        };
        assert_eq!(refused.len(), 1);
        assert_eq!(
            refused[0].0,
            PathBuf::from("a.rs"),
            "the refusal does not name the file"
        );
        assert!(
            refused[0].1.contains("2024"),
            "the reason does not name the edition: {}",
            refused[0].1
        );

        // The control, and it is what makes the arm above mean something: the
        // same file at the right edition is formatted rather than refused.
        assert_eq!(run_rustfmt(&dir, &files, Some("2024")), Ok(()));
    }

    /// A `rustfmt.toml` in scope answers the edition, and the flag still wins.
    ///
    /// The half that decides whether a repository was ever broken by this, and
    /// the one that says why passing the edition is not merely belt and braces:
    /// a config declaring the edition already works, a config declaring only
    /// `style_edition` does not, and the flag makes both behave alike.
    #[test]
    fn a_config_answers_the_edition_and_the_flag_overrides_it() {
        let dir = tmp("rustfmt_config");
        write(
            &dir,
            "a.rs",
            "fn f(x: Option<u8>) { if let Some(n) = x && n > 0 { } }\n",
        );
        let files = vec![PathBuf::from("a.rs")];

        // Only the style edition, which is what a consumer was found declaring.
        // It reads as configured and answers nothing about the language.
        write(&dir, "rustfmt.toml", "style_edition = \"2024\"\n");
        assert!(
            run_rustfmt(&dir, &files, None).is_err(),
            "a config declaring only `style_edition` left the language at 2015"
        );

        // The language edition, which does answer it.
        write(&dir, "rustfmt.toml", "edition = \"2024\"\n");
        assert_eq!(
            run_rustfmt(&dir, &files, None),
            Ok(()),
            "a config declaring `edition` needs no flag"
        );

        // And the flag beats the config in the direction that refuses, which is
        // what says it is the flag deciding rather than the config agreeing.
        assert!(
            run_rustfmt(&dir, &files, Some("2015")).is_err(),
            "the flag did not override a config that would have accepted it"
        );
    }

    /// A directory of this test's own, removed and remade so a rerun starts
    /// clean. Under the crate's target directory rather than the system
    /// temporary one, so nothing outside the build tree is written.
    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "core.hooksPath=/dev/null"])
            .args(args)
            .current_dir(dir)
            .env(
                "GIT_CONFIG_GLOBAL",
                mockspace_manifest::ambient::NO_GLOBAL_CONFIG,
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(
            ok.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&ok.stderr)
        );
    }

    /// A landing merge staged the trunk's own file, written by somebody else and
    /// not in rustfmt's shape; the fixer reformatted it, the merge then added a
    /// change neither parent carried, and the phase gate refused the landing as
    /// an authored source edit outside a changelist (a consumer, 6 and 8 November).
    /// Mutation: `authored` returning `staged` whole, so the trunk's file is
    /// rewritten. The control: a file the merge resolved is still formatted.
    #[test]
    fn a_merge_leaves_a_file_it_took_whole_from_the_merged_side_as_that_side_wrote_it() {
        let dir = tmp("merge_takes_a_side");
        let ugly = "fn  f( ) { }\n";
        git(&dir, &["init", "-q", "-b", "trunk"]);
        write(&dir, "theirs.rs", "fn f() {}\n");
        write(&dir, "both.rs", "fn g() {}\n");
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", "base"]);
        git(&dir, &["checkout", "-qb", "side"]);
        write(&dir, "theirs.rs", ugly);
        write(&dir, "both.rs", "fn g() {}\nfn  h( ) { }\n");
        git(&dir, &["commit", "-qam", "side"]);
        git(&dir, &["checkout", "-q", "trunk"]);
        write(&dir, "both.rs", "fn  e( ) { }\nfn g() {}\n");
        git(&dir, &["commit", "-qam", "trunk"]);
        git(&dir, &["merge", "-q", "--no-commit", "--no-ff", "side"]);

        let _ = run(&dir, true, false);

        assert_eq!(
            std::fs::read_to_string(dir.join("theirs.rs")).unwrap(),
            ugly
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("both.rs")).unwrap(),
            "fn e() {}\nfn g() {}\nfn h() {}\n",
            "the file the merge resolved is still formatted"
        );
    }

    /// An octopus names each side it brings in on a line of `MERGE_HEAD`, and a
    /// file taken whole from the second is that side's as much as one from the
    /// first. Mutation: only the first line read (`rev-parse MERGE_HEAD`).
    #[test]
    fn an_octopus_leaves_a_file_taken_whole_from_any_side_it_brings_in() {
        let dir = tmp("octopus_takes_a_side");
        let ugly = "fn  f( ) { }\n";
        git(&dir, &["init", "-q", "-b", "trunk"]);
        write(&dir, "one.rs", "fn a() {}\n");
        write(&dir, "two.rs", "fn b() {}\n");
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", "base"]);
        git(&dir, &["checkout", "-qb", "first"]);
        write(&dir, "one.rs", "fn a() {}\nfn c() {}\n");
        git(&dir, &["commit", "-qam", "first"]);
        git(&dir, &["checkout", "-q", "trunk"]);
        git(&dir, &["checkout", "-qb", "second"]);
        write(&dir, "two.rs", ugly);
        git(&dir, &["commit", "-qam", "second"]);
        git(&dir, &["checkout", "-q", "trunk"]);
        git(&dir, &["merge", "-q", "--no-commit", "first", "second"]);

        let _ = run(&dir, true, false);

        assert_eq!(std::fs::read_to_string(dir.join("two.rs")).unwrap(), ugly);
    }

    /// `rustfmt` given a file formats the files it declares with `mod` as well, and a staged
    /// library file is not the commit of the module beside it.
    /// Mutation: give `rustfmt` the file path instead of its text on the standard input.
    #[test]
    fn a_staged_file_does_not_format_the_files_it_declares() {
        let dir = tmp("declared_module_left_alone");
        let child = "pub fn  b( )  ->u8{ 1 }\n";
        write(&dir, "lib.rs", "mod child;\npub fn  a( )  ->u8{ 2 }\n");
        write(&dir, "child.rs", child);

        run_rustfmt(&dir, &[PathBuf::from("lib.rs")], Some("2021")).unwrap();

        assert_eq!(
            std::fs::read_to_string(dir.join("lib.rs")).unwrap(),
            "mod child;\npub fn a() -> u8 {\n    2\n}\n",
            "the control: the file named is formatted"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("child.rs")).unwrap(),
            child,
            "the module the file declares was rewritten"
        );
    }

    /// A file the repository's `rustfmt.toml` lists under `ignore` is one rustfmt leaves alone
    /// when it is named, and the fixer says the same of it.
    /// Mutation: give `rustfmt` the text of the file on its standard input, which formats it
    /// whatever the list says.
    #[test]
    fn a_file_the_config_ignores_is_left_alone() {
        let dir = tmp("config_ignored_file");
        let ugly = "pub fn  a( )  ->u8{ 1 }\n";
        write(
            &dir,
            "rustfmt.toml",
            "unstable_features = true\nignore = [\"ignored.rs\"]\n",
        );
        write(&dir, "ignored.rs", ugly);
        write(&dir, "kept.rs", ugly);

        run_rustfmt(
            &dir,
            &[PathBuf::from("ignored.rs"), PathBuf::from("kept.rs")],
            Some("2021"),
        )
        .unwrap();

        assert_eq!(
            std::fs::read_to_string(dir.join("kept.rs")).unwrap(),
            "pub fn a() -> u8 {\n    1\n}\n",
            "the control: a file the list does not name is formatted"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("ignored.rs")).unwrap(),
            ugly,
            "a file the config ignores was formatted"
        );
    }

    /// A generated file is one rustfmt leaves alone under `format_generated_files = false`.
    /// Mutation: give `rustfmt` the text of the file on its standard input, which has no path
    /// to tell it so.
    #[test]
    fn a_generated_file_is_left_alone_under_the_option() {
        let dir = tmp("config_generated_file");
        let ugly = "// @generated\npub fn  a( )  ->u8{ 1 }\n";
        write(
            &dir,
            "rustfmt.toml",
            "unstable_features = true\nformat_generated_files = false\n",
        );
        write(&dir, "gen.rs", ugly);
        write(&dir, "hand.rs", "pub fn  a( )  ->u8{ 1 }\n");

        run_rustfmt(
            &dir,
            &[PathBuf::from("gen.rs"), PathBuf::from("hand.rs")],
            Some("2021"),
        )
        .unwrap();

        assert_eq!(
            std::fs::read_to_string(dir.join("hand.rs")).unwrap(),
            "pub fn a() -> u8 {\n    1\n}\n",
            "the control: a file with no marker is formatted"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("gen.rs")).unwrap(),
            ugly,
            "a generated file was formatted under the option that leaves it"
        );
    }

    /// A module the file declares may be missing, and the file is formatted all the same.
    /// Mutation: leave the children to `rustfmt`, which looks for the module and fails.
    #[test]
    fn a_declared_module_that_is_missing_does_not_fail_the_file() {
        let dir = tmp("declared_module_missing");
        write(&dir, "lib.rs", "mod nowhere;\npub fn  a( )  ->u8{ 2 }\n");

        run_rustfmt(&dir, &[PathBuf::from("lib.rs")], Some("2021")).unwrap();

        assert_eq!(
            std::fs::read_to_string(dir.join("lib.rs")).unwrap(),
            "mod nowhere;\npub fn a() -> u8 {\n    2\n}\n",
        );
    }

    /// A module the file declares may not parse, and the file is formatted, the module as it was.
    /// Mutation: leave the children to `rustfmt`, which parses the module and fails on it.
    #[test]
    fn a_declared_module_that_does_not_parse_does_not_fail_the_file() {
        let dir = tmp("declared_module_broken");
        let broken = "pub fn  b( ->{ \n";
        write(&dir, "lib.rs", "mod child;\npub fn  a( )  ->u8{ 2 }\n");
        write(&dir, "child.rs", broken);

        run_rustfmt(&dir, &[PathBuf::from("lib.rs")], Some("2021")).unwrap();

        assert_eq!(
            std::fs::read_to_string(dir.join("lib.rs")).unwrap(),
            "mod child;\npub fn a() -> u8 {\n    2\n}\n",
            "the control: the file named is formatted"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("child.rs")).unwrap(),
            broken
        );
    }

    /// A file staged in part is not formatted: its working copy holds edits the commit does not
    /// carry, and a formatter that rewrote it would rewrite those too. The action line names it
    /// and says what became of it.
    /// Mutation: leave the partly staged file in the formatter's list.
    #[test]
    fn a_partially_staged_file_is_not_formatted() {
        let dir = tmp("partially_staged_not_formatted");
        let ugly = "pub fn  a( )  ->u8{ 1 }\n";
        git(&dir, &["init", "-q", "-b", "trunk"]);
        write(&dir, "part.rs", "pub fn a() -> u8 {\n    0\n}\n");
        write(&dir, "whole.rs", "pub fn a() -> u8 {\n    0\n}\n");
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", "base"]);
        write(&dir, "part.rs", ugly);
        write(&dir, "whole.rs", ugly);
        git(&dir, &["add", "."]);
        let withheld = "pub fn  a( )  ->u8{ 3 }\n";
        write(&dir, "part.rs", withheld);

        let actions = run(&dir, true, false);

        assert_eq!(
            std::fs::read_to_string(dir.join("whole.rs")).unwrap(),
            "pub fn a() -> u8 {\n    1\n}\n",
            "the control: a file staged whole is formatted"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("part.rs")).unwrap(),
            withheld,
            "the working copy of a file staged in part was rewritten"
        );
        let staged = Command::new("git")
            .args(["show", ":part.rs"])
            .current_dir(&dir)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&staged.stdout),
            ugly,
            "its staged content moved"
        );
        assert!(
            actions
                .iter()
                .any(|a| a.contains("part.rs") && a.contains("not formatted")),
            "no action line names the file and says it was not formatted: {actions:?}"
        );
    }

    /// A file staged in part holds edits the commit does not carry, and `cargo clippy --fix`
    /// rewrites the working copy of every file of the package, that one included. The working
    /// copy and the index of such a file are as they were after the run, and a file staged whole
    /// is still fixed, which is what shows clippy ran.
    /// Mutation: write nothing back after clippy, so the working copy keeps what clippy made of it.
    #[test]
    fn a_partially_staged_file_clippy_would_fix_is_left_as_it_was() {
        let dir = tmp("partially_staged_not_clippy_fixed");
        let base = "pub fn a() -> u8 {\n    0\n}\n";
        let staged = "pub fn a() -> u8 {\n    return 1;\n}\n";
        let withheld = "pub fn a() -> u8 {\n    return 2;\n}\n";
        git(&dir, &["init", "-q", "-b", "trunk"]);
        write(
            &dir,
            "Cargo.toml",
            "[package]\nname = \"partly_staged_probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [lib]\npath = \"src/lib.rs\"\n\n[workspace]\n",
        );
        std::fs::create_dir_all(dir.join("src")).unwrap();
        write(&dir, "src/lib.rs", &format!("pub mod whole;\n{base}"));
        write(&dir, "src/whole.rs", base);
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", "base"]);
        write(&dir, "src/lib.rs", &format!("pub mod whole;\n{staged}"));
        write(&dir, "src/whole.rs", staged);
        git(&dir, &["add", "src/lib.rs", "src/whole.rs"]);
        let withheld = format!("pub mod whole;\n{withheld}");
        write(&dir, "src/lib.rs", &withheld);
        let index_before = Command::new("git")
            .args(["show", ":src/lib.rs"])
            .current_dir(&dir)
            .output()
            .unwrap()
            .stdout;

        let _ = run(&dir, false, true);

        assert_eq!(
            std::fs::read_to_string(dir.join("src/whole.rs")).unwrap(),
            "pub fn a() -> u8 {\n    1\n}\n",
            "the control: a file staged whole is fixed, so clippy ran"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("src/lib.rs")).unwrap(),
            withheld,
            "the working copy of a file staged in part was rewritten"
        );
        let index_after = Command::new("git")
            .args(["show", ":src/lib.rs"])
            .current_dir(&dir)
            .output()
            .unwrap()
            .stdout;
        assert_eq!(index_after, index_before, "its staged content moved");
    }

    /// Each file is tried alone, so what rustfmt refuses is counted and named by the file and not
    /// by the group it sat in, and what it did not refuse is counted as formatted.
    /// Mutation: count the whole edition group as skipped on a refusal, and name no file.
    #[test]
    fn a_refused_file_is_counted_and_named_and_the_rest_are_formatted() {
        let dir = tmp("refused_file_named");
        git(&dir, &["init", "-q", "-b", "trunk"]);
        write(
            &dir,
            "Cargo.toml",
            "[package]\nname = \"t\"\nedition = \"2015\"\n",
        );
        // A let chain is 2024 and only 2024, so at edition 2015 it is refused.
        let refused = "fn f(x: Option<u8>) { if let Some(n) = x && n > 0 { } }\n";
        write(&dir, "refused.rs", refused);
        write(&dir, "fine.rs", "pub fn  a( )  ->u8{ 1 }\n");
        write(&dir, "also_fine.rs", "pub fn  b( )  ->u8{ 1 }\n");
        git(&dir, &["add", "."]);

        let actions = run(&dir, true, false);

        let said = actions.join("\n");
        assert!(
            actions
                .iter()
                .any(|a| a.contains("1 file(s)") && a.contains("refused.rs")),
            "no line counts one refusal and names the file: {said}"
        );
        assert!(
            actions
                .iter()
                .any(|a| a.contains("rustfmt 2 staged file(s)")),
            "the files rustfmt did not refuse are not counted as formatted: {said}"
        );
        assert!(
            !said.contains("fine.rs"),
            "a file that was formatted is named among the refused: {said}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("refused.rs")).unwrap(),
            refused
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("fine.rs")).unwrap(),
            "pub fn a() -> u8 {\n    1\n}\n",
        );
    }

    /// A file that is already formatted is not written, so its modification time stays and
    /// nothing downstream rebuilds for a formatter that changed nothing.
    #[test]
    fn a_formatted_file_is_not_written() {
        let dir = tmp("formatted_file_not_written");
        write(&dir, "lib.rs", "pub fn a() {}\n");
        let before = std::fs::metadata(dir.join("lib.rs"))
            .unwrap()
            .modified()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));

        run_rustfmt(&dir, &[PathBuf::from("lib.rs")], Some("2021")).unwrap();

        let after = std::fs::metadata(dir.join("lib.rs"))
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(before, after);
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target/tmp/autofix")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, name: &str, text: &str) {
        std::fs::write(dir.join(name), text).unwrap();
    }
}
