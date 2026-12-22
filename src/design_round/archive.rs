//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[derive(Copy, Clone)]
pub(crate) enum ArchiveKind {
    Closed,
    Abandoned,
}

impl ArchiveKind {
    pub(crate) fn meta_status_line(self) -> &'static str {
        match self {
            ArchiveKind::Closed => "abandoned: false",
            ArchiveKind::Abandoned => "abandoned: true",
        }
    }

    pub(crate) fn tag_suffix(self) -> &'static str {
        match self {
            ArchiveKind::Closed => "end",
            ArchiveKind::Abandoned => "abandoned",
        }
    }

    pub(crate) fn commit_subject(self, archive_dir_name: &str) -> String {
        match self {
            ArchiveKind::Closed => format!("chore: close design round {archive_dir_name}"),
            ArchiveKind::Abandoned => {
                format!("chore: archive abandoned round {archive_dir_name}")
            },
        }
    }

    pub(crate) fn announce_verb(self) -> &'static str {
        match self {
            ArchiveKind::Closed => "round closed",
            ArchiveKind::Abandoned => "round archived (abandoned)",
        }
    }
}

/// Pick a non-colliding archive directory name. Returns `base` when it is free
/// (per the `exists` predicate); otherwise appends `-2`, `-3`, ... until a free
/// name is found. Pure over the predicate so the collision walk is unit-testable
/// without touching the filesystem.
pub(crate) fn disambiguate_archive_name(base: &str, exists: impl Fn(&str) -> bool) -> String {
    if !exists(base) {
        return base.to_string();
    }
    let mut suffix = 2u32;
    loop {
        let candidate = format!("{base}-{suffix}");
        if !exists(&candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

/// The flat files of `design_rounds/` split by whether a close takes them.
pub(crate) struct RoundFiles {
    pub(crate) taken: Vec<String>,
    pub(crate) left:  Vec<String>,
}

/// Which of the flat files `names` (README excluded) belong to the round being
/// closed, and which are another's.
///
/// `design_rounds/` holds one round's changelists at a time but any number of
/// topics, because a topic is filed while another round is in flight or parked
/// for the next. Nothing in a topic's name says which round it is for: it is
/// stamped when it was written, which is before its round's changelists
/// (the usual case) or after, and a parked one is re-filed under a new stamp
/// each time. So a file is the round's when what a round is made of says so:
///
/// - it is a changelist, of any status, because the phase is read over every
///   changelist in the directory and they are the round;
/// - or it starts with the id of one of those changelists. A round opened with
///   `cargo mock round-id` has one id throughout, but an older round stamped
///   its doc and its src changelist apart, and a file written beside either
///   carries that changelist's id;
/// - or one of those changelists names it, which is how a topic written earlier
///   under an id of its own is tied to the round that answers it.
///
/// Anything else is left where it is, flat and open. A topic of the round that
/// no changelist names is therefore left too, which is the visible mistake of
/// the two: it still reads as open, where a swept topic read as closed.
/// `read` returns a file's text, or `None` where it cannot be read.
pub(crate) fn files_of_round(
    names: &[String],
    read: impl Fn(&str) -> Option<String>,
) -> RoundFiles {
    let changelists: Vec<(&String, ChangelistName)> = names
        .iter()
        .filter_map(|n| ChangelistName::parse(n).map(|name| (n, name)))
        .collect();
    let ids: Vec<&str> = changelists.iter().map(|(_, name)| name.id()).collect();
    let text: String = changelists
        .iter()
        .filter_map(|(n, _)| read(n))
        .collect::<Vec<_>>()
        .join("\n");

    let (mut taken, mut left): (Vec<String>, Vec<String>) =
        names.iter().cloned().partition(|name| {
            ChangelistName::parse(name).is_some()
                || lint_rules::round_id::split_prefix(name)
                    .is_some_and(|(id, rest)| rest.starts_with('_') && ids.contains(&id))
                || names_file(&text, name)
        });
    // Name order, so what a close reports it left reads the same however the directory was listed.
    taken.sort();
    left.sort();
    RoundFiles {
        taken,
        left,
    }
}

/// Whether `text` names the file `name` as a whole, rather than only holding its characters
/// inside the name of a longer file.
///
/// A character that can continue a file name before or after an occurrence makes it part of a
/// longer name. A full stop after it ends a sentence unless a name character follows that, which
/// is the `.orig` of `topic.md.orig`.
fn names_file(text: &str, name: &str) -> bool {
    let continues = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
    text.match_indices(name).any(|(at, _)| {
        let before = text[.. at].chars().next_back();
        let mut after = text[at + name.len() ..].chars();
        let ends_here = match after.next() {
            None => true,
            Some('.') => !after.next().is_some_and(continues),
            Some(c) => !continues(c),
        };
        ends_here && !before.is_some_and(|c| continues(c) || c == '.')
    })
}

/// The round a `--take` with no round open files under: of the closed rounds of `dr`, the ones with
/// a `.meta` and not abandoned, the one with the greatest id.
pub(crate) fn round_taking(dr: &Path) -> Option<String> {
    fs::read_dir(dr)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| lint_rules::round_id::is_round_dir(n) && dr.join(n).join(".meta").is_file())
        .max()
}

/// When a closed round closed, as far as its `.meta` tells.
///
/// The minute `close` wrote as `close_at`; for a round closed before it wrote one, the minute of the
/// closing commit from the sha `.meta` recorded; the day alone only where that commit cannot be
/// read. It is the local clock of the machine that closed the round, compared with the one that
/// stamped a topic, so it is a boundary on one machine and a good guess across two.
pub(crate) struct ClosedAt {
    stamp:         String,
    to_the_minute: bool,
}

impl ClosedAt {
    pub(crate) fn read(cfg: &Config, dr: &Path, round: &str) -> Self {
        let meta = fs::read_to_string(dr.join(round).join(".meta")).unwrap_or_default();
        let field = |key: &str| {
            meta.lines()
                .find_map(|l| l.strip_prefix(key))
                .map(str::trim)
        };
        let minute = field("close_at:")
            .and_then(valid_minute)
            .map(str::to_string)
            .or_else(|| field("closed:").and_then(|sha| git_commit_stamp(cfg, sha)));
        let to_the_minute = minute.is_some();
        let day = || {
            field("close_date:")
                .map(|d| d.chars().filter(char::is_ascii_digit).collect())
                .unwrap_or_default()
        };
        Self {
            stamp: minute.unwrap_or_else(day),
            to_the_minute,
        }
    }
}

/// Why a `--take` with no round open refuses to file `name` under `round`, or `None` where it files
/// it. A topic stamped after the round closed is the next round's, not this one's, and while a new
/// round is open in TOPIC that is the only thing keeping its topics out of the old one.
pub(crate) fn take_refusal(name: &str, round: &str, closed: &ClosedAt) -> Option<String> {
    let Some((id, _)) = lint_rules::round_id::split_prefix(name) else {
        return Some(
            "no round id leads the name, so there is no telling whose it is; only a stamped flat file is taken"
                .to_string(),
        );
    };
    let width = closed.stamp.len().min(12);
    if closed.stamp.is_empty() || id[.. id.len().min(width)] <= closed.stamp[..] {
        return None;
    }
    let when = if closed.to_the_minute { "the minute" } else { "the day" };
    Some(format!(
        "stamped after {when} {round} closed ({}), so it is the next round's and stays flat",
        closed.stamp
    ))
}

/// What the archive of `round` prints of the flat files it left, or `None` when it left none: under
/// each its name, and the command that files it under the round or why none does. Read once the
/// round's `.meta` is written, since a `--take` reads it too.
pub(crate) fn leaving(cfg: &Config, dr: &Path, round: &str, left: &[String]) -> Option<String> {
    if left.is_empty() {
        return None;
    }
    let taking = round_taking(dr);
    let closed = ClosedAt::read(cfg, dr, round);
    let mut out = String::from("left flat (no id of its changelists, named by none of them):");
    for name in left {
        let carried = match &taking {
            Some(r) if r == round => {
                match take_refusal(name, round, &closed) {
                    None => {
                        format!(
                            "if it is this round's: cargo mock close --take {}",
                            crate::shell_word::sh_word(name)
                        )
                    },
                    Some(why) => why,
                }
            },
            Some(other) => {
                format!(
                    "`--take` files under {other}, the closed round with the greatest id, and not under this one"
                )
            },
            None => "no round is closed for `--take` to file it under".to_string(),
        };
        out.push_str(&format!("\n  {name}\n    {carried}"));
    }
    out.push_str(
        "\n  a topic of this round is filed before the branch lands; one of a later round, or with no command \
         beside it, stays flat for the next round's changelist to name",
    );
    // Where no file carries a round id, `archive` has nothing to name its round by and refuses.
    if left
        .iter()
        .any(|name| lint_rules::round_id::split_prefix(name).is_some())
    {
        out.push_str(
            "; `cargo mock archive` takes every flat file, for topics nothing will answer",
        );
    }
    Some(out)
}

/// Move the files `files_of_round` takes (every one, for an abandoned round
/// with no changelist) under `dr` into a `<archive_dir_name>/` subdirectory and
/// emit `.meta` + `.history` metadata. Stages the moves
/// for commit (or prints the manual command if `auto_commit` is unset)
/// and tags `round/<archive_dir_name>/<suffix>` on success.
pub(crate) fn perform_archive(
    cfg: &Config,
    opts: &SubcmdOpts,
    dr: &Path,
    archive_dir_name: &str,
    kind: ArchiveKind,
    take: &[String],
) -> ExitCode {
    // Before anything is created or moved: a `--take` naming no flat file is a typo, and going on
    // would leave the file it was meant for flat.
    let unknown: Vec<&String> = take
        .iter()
        .filter(|n| *n == "README.md" || n.contains('/') || !dr.join(n.as_str()).is_file())
        .collect();
    if !unknown.is_empty() {
        for name in unknown {
            eprintln!("error: --take {name}: no such flat file in design_rounds/");
        }
        return ExitCode::FAILURE;
    }

    // Disambiguate a colliding archive dir within this tree. The round id is
    // the earliest changelist's id (determine_round_name); ids made by
    // `cargo mock round-id` carry a tag and do not repeat, but a bare minute
    // from an older round still can, and the second close would otherwise
    // hard-error with a complete-but-unarchivable round. Append `-2`, `-3`, ...
    // until the name is free so a finished round always archives; the
    // disambiguated name flows into the dir, `.meta` round id, commit subject,
    // and tag uniformly. This cannot see another branch: two branches that
    // closed the same name meet in `merge-round-meta`, which refuses the merge.
    let final_name = disambiguate_archive_name(archive_dir_name, |n| dr.join(n).exists());
    if final_name != archive_dir_name {
        eprintln!(
            "note: archive dir {archive_dir_name}/ already exists (round-id collision); \
             archiving as {final_name}/ instead"
        );
    }
    let archive_dir_name: &str = &final_name;
    let archive_dir = dr.join(archive_dir_name);

    fs::create_dir_all(&archive_dir).expect("failed to create archive directory");

    let mut flat: Vec<String> = fs::read_dir(dr)
        .expect("can't read design_rounds")
        .flatten()
        .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|name| name != "README.md")
        .collect();
    flat.sort();
    // A round with changelists has them to tell its files by, closed or abandoned alike, so a
    // topic parked beside an abandoned round stays flat and open. An abandoned round in the TOPIC
    // phase has no changelist, and there `archive` takes every flat file, which is what it did
    // before changelists told the files apart.
    let has_changelists = flat
        .iter()
        .any(|name| ChangelistName::parse(name).is_some());
    let RoundFiles {
        taken,
        left,
    } = if matches!(kind, ArchiveKind::Abandoned) && !has_changelists {
        RoundFiles {
            taken: flat,
            left:  Vec::new(),
        }
    } else {
        let mut files = files_of_round(&flat, |name| fs::read_to_string(dr.join(name)).ok());
        // What the caller said belongs to the round: a topic stamped before its changelists,
        // which nothing in a locked changelist can be edited to name any more.
        for name in take {
            if let Some(at) = files.left.iter().position(|n| n == name) {
                files.taken.push(files.left.remove(at));
            }
        }
        files.taken.sort();
        files
    };

    let mut touched = Vec::new();
    let mut moved = 0u32;
    for name in &taken {
        let old_path = dr.join(name);
        let dest = archive_dir.join(name);
        touched.push(old_path.clone());
        fs::rename(&old_path, &dest).unwrap_or_else(|e| panic!("failed to move {name}: {e}"));
        touched.push(dest);
        moved += 1;
    }

    eprintln!("moved {moved} files to {archive_dir_name}/");

    let head_sha = git_head_sha(cfg);
    let today = chrono_date();
    let close_at = minute_stamp()
        .map(|m| format!("close_at: {m}\n"))
        .unwrap_or_default();
    let meta = format!(
        "round: {archive_dir_name}\nclosed: {head_sha}\nclose_date: {today}\n{close_at}{}\n",
        kind.meta_status_line(),
    );
    let meta_path = archive_dir.join(".meta");
    fs::write(&meta_path, &meta).expect("failed to write .meta");
    touched.push(meta_path);
    eprintln!("wrote .meta");

    let history = git_round_log(cfg);
    if !history.is_empty() {
        let history_path = archive_dir.join(".history");
        fs::write(&history_path, &history).expect("failed to write .history");
        touched.push(history_path);
        eprintln!("wrote .history");
    }

    eprintln!("{}: {archive_dir_name}", kind.announce_verb());
    let msg = kind.commit_subject(archive_dir_name);
    commit_or_suggest(cfg, opts, &touched, &msg);

    let tag_name = format!("round/{archive_dir_name}/{}", kind.tag_suffix());
    if opts.auto_commit {
        let tag_result = Command::new("git")
            .args(["tag", &tag_name])
            .current_dir(&cfg.repo_root)
            .status();
        match tag_result {
            Ok(s) if s.success() => eprintln!("tagged: {tag_name}"),
            _ => eprintln!("warning: failed to create tag {tag_name}"),
        }
    } else {
        eprintln!("    git tag {tag_name}");
    }

    // Last, since it is what is left to do.
    if let Some(notice) = leaving(cfg, dr, archive_dir_name, &left) {
        eprintln!("{notice}");
    }

    ExitCode::SUCCESS
}

/// Earliest 12-digit timestamp prefix among files in `dr`.
///
/// Used by `cmd_archive` when no changelist exists (TOPIC-only
/// abandonments), where the earliest file of any kind names the round. Skips README,
/// subdirectories, and any file lacking the canonical `YYYYMMDDHHMM_*` prefix.
pub(crate) fn determine_round_name_from_dir(dr: &Path) -> Option<String> {
    let entries = fs::read_dir(dr).ok()?;
    let mut prefixes: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "README.md" {
            continue;
        }
        if let Some((id, _)) = lint_rules::round_id::split_prefix(&name) {
            prefixes.push(id.to_string());
        }
    }
    prefixes.sort();
    prefixes.into_iter().next()
}

/// Determine a round name from the changelist filenames.
/// Uses the timestamp prefix of the earliest changelist.
pub(crate) fn determine_round_name(cls: &[ParsedChangelist]) -> String {
    // Prefer non-deprecated changelists for naming.
    let relevant: Vec<&ParsedChangelist> = cls
        .iter()
        .filter(|cl| !cl.name().status().is_deprecated())
        .collect();
    let candidates: Vec<&ParsedChangelist> =
        if relevant.is_empty() { cls.iter().collect() } else { relevant };

    // The earliest file name has the earliest id; its name holds the id the round is called by.
    candidates
        .into_iter()
        .map(|cl| cl.name())
        .min_by_key(|name| name.file_name())
        .map_or_else(|| "unknown-round".to_string(), |name| name.id().to_string())
}

// ---------------------------------------------------------------------------
// migrate
// ---------------------------------------------------------------------------
