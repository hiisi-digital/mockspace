//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A workspace that takes this crate and the newest candidate of the merge rule's crate the
//! crate's requirement admits resolves with one version of it, and the crate builds against it.
//!
//! The candidate is read from the local cache of the registry, so the check runs offline.

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::path::Path;
use std::process::Command;

/// The newest candidate of the merge rule's crate the requirement admits.
const NEWEST: &str = "0.0.3-rc.2";

#[test]
fn the_crate_builds_in_a_workspace_that_requires_the_newest_candidate_it_admits() {
    let here = Path::new(".").canonicalize().unwrap();
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let ws = d.path().join("ws");
    std::fs::create_dir_all(ws.join("src")).unwrap();
    std::fs::write(ws.join("src/lib.rs"), "").unwrap();
    std::fs::write(
        ws.join("Cargo.toml"),
        format!(
            "[package]\nname = \"takes-the-registry\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[workspace]\n\n[dependencies]\nmockspace-registry = {{ path = {:?} }}\nrenki-config = \"={NEWEST}\"\n",
            here.display().to_string()
        ),
    )
    .unwrap();

    let out = Command::new("cargo")
        .args(["check", "--offline", "--quiet", "--manifest-path"])
        .arg(ws.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(d.path().join("target"))
        .current_dir(&ws)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "the workspace does not resolve or build beside renki-config {NEWEST}:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lock = std::fs::read_to_string(ws.join("Cargo.lock")).unwrap();
    let versions: Vec<&str> = lock
        .split("[[package]]")
        .filter(|p| p.contains("name = \"renki-config\""))
        .filter_map(|p| p.lines().find_map(|l| l.strip_prefix("version = \"")))
        .map(|v| v.trim_end_matches('"'))
        .collect();
    assert_eq!(versions, [NEWEST], "{lock}");
}
