//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The difference of two runs.

/// The lines only in `before` and the lines only in `after`.
pub fn diff(before: &[String], after: &[String]) -> (Vec<String>, Vec<String>) {
    let gone = before
        .iter()
        .filter(|l| !after.contains(l))
        .cloned()
        .collect();
    let new = after
        .iter()
        .filter(|l| !before.contains(l))
        .cloned()
        .collect();
    (gone, new)
}
