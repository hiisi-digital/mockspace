//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};

use super::*;

/// Either surgically commit the exact files we touched, or print a suggestion.
///
/// When `opts.auto_commit` is true, commits ONLY the named files, through a
/// temporary index (`crate::plumbing`), so anything somebody has staged
/// elsewhere stays staged and no other modification is carried. No stash
/// needed. The real index is then brought to the new `HEAD` for those paths
/// alone, so `git status` is clean afterwards.
///
/// A file a data ref holds is none of the branch's, so it is left out of the commit, and the command
/// that saves it in the ref is named.
pub(crate) fn commit_or_suggest(cfg: &Config, opts: &SubcmdOpts, files: &[PathBuf], message: &str) {
    let root = &cfg.repo_root;
    let (rels, saves) = match by_holder(cfg, files) {
        Ok(split) => split,
        Err(e) => {
            eprintln!("error: {e}");
            suggest_fallback(cfg, message);
            eprintln!("  that leaves out what a data ref holds, which these save:");
            for decl in &cfg.data_refs {
                eprintln!("    cargo mock data-refs commit {}", decl.namespace());
            }
            return;
        },
    };
    let to_save = || {
        for (ns, held) in &saves {
            eprintln!(
                "  the data ref `{ns}` holds {} of the files, which are on disk and in no commit yet\n  \
                 to save them:\n    cargo mock data-refs commit {ns}",
                held.len()
            );
        }
    };
    if rels.is_empty() {
        to_save();
        return;
    }
    if !opts.auto_commit {
        // the ignore rules keep what a ref holds out of this `git add`
        let dr_rel = pathdiff(root, &cfg.mock_dir.join("design_rounds"));
        eprintln!();
        eprintln!("  to commit:");
        eprintln!("    git add {dr_rel} && git commit -m \"{message}\"");
        to_save();
        return;
    }

    // A surgical commit of exactly our files, built through a temporary index
    // so the real one is never read while it is made. See `crate::plumbing`.
    match crate::plumbing::commit_paths(root, &rels, message, false, &[]) {
        Ok(_) => eprintln!("  committed: {message}"),
        Err(e) => {
            eprintln!("error: {e}");
            suggest_fallback(cfg, message);
            to_save();
            return;
        },
    }

    // The commit was built beside the real index, so the real one still holds
    // the old layout: `git status` would show the transition as staged renames
    // and deletions beside untracked files, and a check reading the index (the
    // pre-push one reads the locked changelist) would see it as modified. Bring
    // the paths the commit carried to the new HEAD. Path-limited rather than a
    // whole `git reset`, so anything somebody has staged elsewhere stays
    // staged. The working tree is never touched.
    if let Err(e) = crate::plumbing::sync_index_to_head(root, &rels) {
        eprintln!("warning: the commit landed but the index was not brought to it: {e}");
        eprintln!("  run: git reset -q");
    }
    to_save();
}

/// Files on disk, by the namespace of the data ref that holds them.
type HeldFiles = BTreeMap<String, BTreeSet<String>>;

/// The paths of `files` the branch holds, from the repository root, and those of the rest that are
/// there by the data ref that holds them.
fn by_holder(cfg: &Config, files: &[PathBuf]) -> Result<(Vec<String>, HeldFiles), String> {
    let mut refs = Vec::new();
    for decl in &cfg.data_refs {
        refs.push((
            decl.namespace(),
            decl.holder(&cfg.repo_root, &cfg.mock_dir)?,
        ));
    }
    let mut saves = HeldFiles::new();
    let mut branch = Vec::new();
    for rel in files.iter().map(|f| pathdiff(&cfg.repo_root, f)) {
        match refs.iter().find(|(_, holds)| holds(&rel)) {
            Some((ns, _)) => {
                if cfg.repo_root.join(&rel).exists() {
                    saves.entry((*ns).to_string()).or_default().insert(rel);
                }
            },
            None => branch.push(rel),
        }
    }
    Ok((branch, saves))
}

/// Print fallback manual commit instructions.
pub(crate) fn suggest_fallback(cfg: &Config, message: &str) {
    let dr_rel = pathdiff(&cfg.repo_root, &cfg.mock_dir.join("design_rounds"));
    eprintln!("  to commit manually:");
    eprintln!("    git add {dr_rel} && git commit -m \"{message}\"");
}

/// Get a relative path from base to target.
pub(crate) fn pathdiff(base: &Path, target: &Path) -> String {
    target
        .strip_prefix(base)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| target.to_string_lossy().to_string())
}

pub(crate) fn git_head_sha(cfg: &Config) -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&cfg.repo_root)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "<unknown>".to_string())
}

pub(crate) fn git_round_log(cfg: &Config) -> String {
    // Get log since the round/*/start tag, or last 50 commits.
    Command::new("git")
        .args(["log", "--oneline", "-50"])
        .current_dir(&cfg.repo_root)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default()
}

pub(crate) fn chrono_date() -> String {
    // Simple date without chrono dependency.
    Command::new("date")
        .args(["+%Y-%m-%d"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

/// The twelve-digit local `YYYYMMDDHHMM` minute now, the form a round id carries. `close` writes it
/// into `.meta` as `close_at`, so a later `--take` compares a topic's stamp with the minute the round
/// closed and not with whichever commit happened to precede the closing one.
pub(crate) fn minute_stamp() -> Option<String> {
    let out = Command::new("date").args(["+%Y%m%d%H%M"]).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    valid_minute(text.trim()).map(str::to_string)
}

/// The twelve-digit local `YYYYMMDDHHMM` stamp of commit `sha`, the form a round id carries, or
/// `None` when the commit cannot be read (no git, or a `.meta` that recorded no sha). A round closed
/// before `close` wrote `close_at` is taken against this minute.
pub(crate) fn git_commit_stamp(cfg: &Config, sha: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["show", "-s", "--format=%cd", "--date=format-local:%Y%m%d%H%M", sha])
        .current_dir(&cfg.repo_root)
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status
        .success()
        .then(|| valid_minute(text.trim()).map(str::to_string))
        .flatten()
}

/// `s` when it is a twelve-digit `YYYYMMDDHHMM`, else nothing.
pub(crate) fn valid_minute(s: &str) -> Option<&str> {
    (s.len() == 12 && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over_closed_rounds(root: &Path, include: &str) -> Config {
        let mut cfg = Config::from_dir(Path::new("/nonexistent-mock-dir"));
        cfg.repo_root = root.to_path_buf();
        cfg.mock_dir = root.join("mock");
        cfg.data_refs = vec![crate::data_refs::DataRefDecl {
            namespace: Some("rounds".to_string()),
            path: Some("design_rounds".to_string()),
            include: Some(vec![include.to_string()]),
            ..Default::default()
        }];
        cfg
    }

    #[test]
    fn a_ref_is_named_for_the_files_it_holds_that_are_there_and_for_no_other() {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let rounds = tmp.path().join("mock/design_rounds");
        std::fs::create_dir_all(rounds.join("id")).unwrap();
        std::fs::write(rounds.join("id/there.md"), "x").unwrap();
        let cfg = over_closed_rounds(tmp.path(), "*/**");
        let (there, gone, flat) = (
            rounds.join("id/there.md"),
            rounds.join("id/gone.md"),
            rounds.join("flat.md"),
        );
        let (branch, saves) = by_holder(&cfg, &[there.clone(), there, gone.clone(), flat]).unwrap();
        assert_eq!(
            branch,
            ["mock/design_rounds/flat.md"],
            "gone or not, the branch's own is its"
        );
        let held: Vec<_> = saves["rounds"].iter().map(String::as_str).collect();
        assert_eq!(held, ["mock/design_rounds/id/there.md"]);
        assert_eq!(
            by_holder(&cfg, &[gone]).unwrap(),
            (Vec::new(), HeldFiles::new())
        );
    }
}
