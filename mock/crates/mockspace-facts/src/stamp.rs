//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Stamped names: a name that opens on one of the forms a config lists.

/// The forms a stamp takes by default, in the order a name is tried against them: first match
/// wins. `N` is a digit, `A` a lowercase letter or digit, `$` the end of the name, anything else
/// itself. A form ending on `N` takes a name only where the next character is no digit.
pub const DEFAULT_FORMS: &[&str] = &[
    "NNNNNNNNNNNN-AAAA_",
    "NNNNNNNNTNNNNNNZ-",
    "NNNNNNNNNNNN_",
    "NNNNNNNNNNNN-",
    "NNNN-NN-NN-",
    "NNNN-NN-NN_",
    "NNNN_NN_NN_",
    "NNNNNNNN-NNNN_",
    "NNNNNNNNN_",
    "NNNNNNNNNNNNNN",
    "NNNNNNNNNNNN$",
    "NNNN-NN-NN$",
    "tNNNNNNNNNNNN_",
    "tNNNNNNNNNNNN$",
];

/// The length in bytes of the stamp `form` finds at the start of `name`, or `None` where it does
/// not open on it.
#[must_use]
pub fn stamp_len(form: &str, name: &str) -> Option<usize> {
    let n = name.as_bytes();
    let mut at = 0;
    for p in form.bytes() {
        if p == b'$' {
            return (at == n.len()).then_some(at);
        }
        let b = *n.get(at)?;
        let ok = match p {
            b'N' => b.is_ascii_digit(),
            b'A' => b.is_ascii_digit() || b.is_ascii_lowercase(),
            lit => b == lit,
        };
        if !ok {
            return None;
        }
        at += 1;
    }
    if form.ends_with('N') && n.get(at).is_some_and(u8::is_ascii_digit) {
        return None;
    }
    Some(at)
}

/// The first form of `forms` that `name` opens on, as its position from one and the stamp's length.
#[must_use]
pub fn first_form(forms: &[String], name: &str) -> Option<(usize, usize)> {
    forms
        .iter()
        .enumerate()
        .find_map(|(i, f)| stamp_len(f, name).map(|len| (i + 1, len)))
}
