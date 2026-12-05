//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The difference of the facts of two trees, each read through the `cfg.toml` it carries, as the
//! binary prints it.

use std::path::Path;
use std::process::Command;

use mockspace_manifest::scratch;

const BIN: &str = env!("CARGO_BIN_EXE_mockspace-facts");

/// The facts the binary prints of the tree under `root`, which must run with no refusal.
fn facts_of(root: &Path) -> Vec<u8> {
    let out = Command::new(BIN)
        .arg(root)
        .arg("--config")
        .arg(root.join("cfg.toml"))
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

/// The exit code and the standard output of `--diff` over the facts of `a` and of `b`.
pub fn differ(a: &Path, b: &Path) -> (Option<i32>, String) {
    let keep = scratch::tempdir().unwrap();
    let (before, after) = (keep.path().join("before"), keep.path().join("after"));
    std::fs::write(&before, facts_of(a)).unwrap();
    std::fs::write(&after, facts_of(b)).unwrap();
    let out = Command::new(BIN)
        .arg("--diff")
        .arg(&before)
        .arg(&after)
        .output()
        .unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}
