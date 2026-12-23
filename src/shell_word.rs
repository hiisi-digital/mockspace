//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Text written as one word of shell, for the scripts the engine generates and the commands it prints.

/// `s` as one word of shell: in single quotes, each single quote spelled `'\''`.
pub(crate) fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// `s` as one word of shell for a person to read and run: as it is where a shell reads it whole, and
/// quoted where it does not.
pub(crate) fn sh_word(s: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/');
    if !s.is_empty() && s.chars().all(plain) { s.to_string() } else { sh_quote(s) }
}
