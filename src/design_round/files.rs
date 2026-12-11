//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// Resolve the design_rounds directory from config.
pub(crate) fn design_rounds_dir(cfg: &Config) -> PathBuf {
    cfg.mock_dir.join("design_rounds")
}

/// Result of a changelist rename: old and new absolute paths + the new filename.
#[derive(Debug)]
pub struct RenameResult {
    /// Where the changelist was.
    pub old_path: PathBuf,
    /// Where it is now.
    pub new_path: PathBuf,
    /// Its new file name.
    pub new_name: String,
}

// ---------------------------------------------------------------------------
// lock
// ---------------------------------------------------------------------------

/// Returns true if the filename uses legacy `YYYY-MM-DD_` prefix format.
pub(crate) fn is_legacy_filename(name: &str) -> bool {
    // Legacy: YYYY-MM-DD_ (11 chars: 4 digits, dash, 2 digits, dash, 2 digits, underscore)
    if name.len() < 11 {
        return false;
    }
    let bytes = name.as_bytes();
    bytes[0 .. 4].iter().all(|b| b.is_ascii_digit())
        && bytes[4] == b'-'
        && bytes[5 .. 7].iter().all(|b| b.is_ascii_digit())
        && bytes[7] == b'-'
        && bytes[8 .. 10].iter().all(|b| b.is_ascii_digit())
        && bytes[10] == b'_'
}

/// Convert a legacy filename to the new naming convention.
///
/// Topics: `2026-03-07_corrections.md` → `202603070000_topic.corrections.md`
/// Changelists: `2026-03-07_changelist.md` → `202603070000_changelist.doc.md`
/// Changelists: `2026-03-07_changelist.lock.md` → `202603070000_changelist.doc.lock.md`
/// Changelists: `2026-03-07_foo_changelist.md` → `202603070000_changelist.doc.md`
pub(crate) fn legacy_to_new_filename(name: &str) -> Option<String> {
    if !is_legacy_filename(name) {
        return None;
    }

    // Extract date parts and convert to compact timestamp.
    let year = &name[0 .. 4];
    let month = &name[5 .. 7];
    let day = &name[8 .. 10];
    let timestamp = format!("{year}{month}{day}0000");

    // Everything after the date prefix (YYYY-MM-DD_).
    let rest = &name[11 ..];

    // Determine if it's a changelist.
    if let Some(cl_pos) = rest.find("changelist") {
        // It's a changelist. Determine the status suffix.
        let after_cl = &rest[cl_pos + "changelist".len() ..];
        let status = if after_cl.starts_with(".lock.md") {
            ClStatus::Locked
        } else if after_cl.starts_with(".deprecated.md") {
            ClStatus::FIRST_DEPRECATED
        } else if after_cl.starts_with(".md") {
            ClStatus::Active
        } else {
            return None;
        };
        return ChangelistName::new(&timestamp, ClKind::Doc, status).map(|name| name.file_name());
    }

    // not a changelist, so what is left is a topic.
    let topic_name = rest.strip_suffix(".md")?;
    if topic_name.is_empty() {
        return None;
    }
    Some(format!("{timestamp}_topic.{topic_name}.md"))
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------
