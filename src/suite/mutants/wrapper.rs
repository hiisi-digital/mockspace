//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! How a mutant's cfg reaches the compiler: the script that stands before it, and what every
//! process of a trial is told of it.

use std::path::Path;

use super::declared::Mutant;

/// The compiler as cargo calls it, with the cfg added for the one package. `before` is a
/// workspace wrapper the caller had, which is called as cargo would have.
pub fn wrapper_script(package: &str, mutant: Option<&Mutant>, before: Option<&str>) -> String {
    let before = before
        .filter(|b| !b.is_empty())
        .map_or(String::new(), |b| format!("{} ", quoted(b)));
    let mut out = "#!/bin/sh\n".to_string();
    if let Some(m) = mutant {
        out.push_str(&format!(
            "[ \"$CARGO_PKG_NAME\" = {} ] && exec {before}\"$@\" --cfg {}\n",
            quoted(package),
            quoted(&m.to_string())
        ));
    }
    out.push_str(&format!("exec {before}\"$@\"\n"));
    out
}

/// One word of a shell command, whatever it holds.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The `[env]` that every process cargo or nextest starts has, and that is no part of their
/// own configuration. A cargo among them builds in `builds`, and between in `between`, whatever
/// the caller's configuration forces.
pub fn env_table(script: &Path, builds: &Path, between: &Path) -> String {
    let mut out = "[env]\n".to_string();
    // A test may take out the variable that says where the trial builds, and its cargo would then
    // build where the caller does.
    let apart = between.join("target");
    for (key, value) in [
        ("RUSTC_WRAPPER", script),
        ("CARGO_TARGET_DIR", builds),
        ("CARGO_BUILD_BUILD_DIR", between),
        ("CARGO_BUILD_TARGET_DIR", &apart),
    ] {
        out.push_str(&format!(
            "{key} = {{ value = {}, force = true }}\n",
            mockspace_manifest::toml_text::basic_string(&value.to_string_lossy())
        ));
    }
    out
}

#[cfg(test)]
#[path = "wrapper_tests.rs"]
mod tests;
