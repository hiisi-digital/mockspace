//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The durable hooks' text and the version that keys their directory move together.
//!
//! The directory is keyed by [`HOOK_VERSION`] so that two revisions of the text never write the
//! same files. A change of the text with no change of the version has two revisions writing one
//! directory, each rewriting the other's hooks on every call.

use super::*;

/// The digest of the durable hooks' text, by version, newest last. One row a version.
///
/// A row follows the text until the version lands on the trunk, and not after: every clone pins the
/// trunk, so a version on it has shipped. From then on its row is never edited. A change of the
/// text of the hooks is a new version with a new row.
const RECORDED: &[(u32, u64)] = &[
    (3, 0x1E0E_F16F_2E7E_8D51),
    (4, 0xA5B4_C78A_6DD6_01C7),
    (5, 0x2D7B_88C4_EC39_33BB),
];

/// The digest of every durable hook's text, written with a placeholder for the version, so that
/// the version alone does not move it.
fn text_digest() -> u64 {
    let mut all = String::new();
    for name in HOOK_NAMES.iter().chain(FOLLOW_UP_HOOKS).chain(CHAIN_HOOKS) {
        all.push_str(&durable_hook(name, 0));
        all.push('\0');
    }
    fingerprint(&all)
}

// Mutation: change any line of a durable hook's text, or of the discovery text, and leave the
// version where it is; the digest of the version no longer matches its row.
#[test]
fn a_change_of_the_durable_hook_text_comes_with_a_new_hook_version() {
    for pair in RECORDED.windows(2) {
        assert!(
            pair[0].0 < pair[1].0,
            "one row a version, newest last: {:?} then {:?}",
            pair[0],
            pair[1]
        );
    }
    let now = text_digest();
    let Some((_, recorded)) = RECORDED
        .iter()
        .find(|(version, _)| *version == HOOK_VERSION)
    else {
        panic!(
            "HOOK_VERSION is {HOOK_VERSION} and no digest is recorded for it: add the row \
             ({HOOK_VERSION}, {now:#018x})"
        );
    };
    assert_eq!(
        *recorded, now,
        "the text of the durable hooks is not the text recorded for version {HOOK_VERSION} \
         ({recorded:#018x}, now {now:#018x}). A version that is on the trunk has shipped, and its \
         row is never edited once it lands: raise HOOK_VERSION and record a row for the new one. \
         Only a version that is not on the trunk yet takes the new digest in its own row"
    );
}
