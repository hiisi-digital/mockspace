//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repository the gates of references to rows are run on: a registry of a slot and an answer,
//! committed, in a directory of its own with a bare remote beside it, and the runs of the binary
//! over it. Shared by the test binaries of those gates, each of which uses all of it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use crate::common;

pub const CONFIG: &str = r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "slot"
title = "Slots"
description = "Something a person needs."

[[registry.namespace]]
key = "answer"
title = "Answers"
description = "What answers a slot."

[[registry.namespace.field]]
name = "slot"
type = "slot"
required = true
description = "The slot this answers."

[[registry.namespace]]
key = "law"
title = "Laws"
description = "A statement that holds."

[[registry.namespace.field]]
name = "rests_on"
type = "ref[]"
required = false
description = "What it rests on."

[[registry.namespace.field]]
name = "text"
type = "string"
required = false
description = "The statement."
"#;

pub fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// The scratch directory and the repository inside it, so a bare remote can sit beside the work
/// tree rather than in it.
pub struct Fixture {
    _dir:     tempfile::TempDir,
    pub root: PathBuf,
}

impl Fixture {
    /// A path under the mock directory.
    pub fn mock(&self, file: &str) -> PathBuf {
        self.root.join("mock").join(file)
    }
}

/// A repository of `slot::display`, an answer and an unrelated file to touch, committed, with
/// `committed` also written and committed when it is given.
pub fn repo(committed: &[(&str, &str)]) -> Fixture {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let root = dir.path().join("repo");
    common::git_init(&root);
    let mock = root.join("mock");
    write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write(&mock.join("mockspace.toml"), CONFIG);
    write(
        &mock.join("registry/slots.toml"),
        "[[slot]]\nid = \"display\"\n",
    );
    write(
        &mock.join("registry/other.toml"),
        "[[answer]]\nid = \"sway\"\nslot = \"display\"\n",
    );
    for (file, text) in committed {
        write(&mock.join(file), text);
    }
    common::git_in_dir(&root, &["add", "-A"]);
    common::git_in_dir(&root, &["commit", "-q", "-m", "chore: base"]);
    Fixture {
        root,
        _dir: dir,
    }
}

/// A bare repository as `origin`, with everything committed so far pushed to it.
pub fn push_base(tmp: &Fixture) {
    let remote = tmp.root.parent().unwrap().join("remote.git");
    let remote = remote.to_str().unwrap();
    common::git_in_dir(&tmp.root, &["init", "-q", "--bare", remote]);
    common::git_in_dir(&tmp.root, &["remote", "add", "origin", remote]);
    common::git_in_dir(&tmp.root, &["push", "-q", "origin", "HEAD:refs/heads/dev"]);
    common::git_in_dir(&tmp.root, &["fetch", "-q", "origin"]);
}

/// Writes `file` under the mock directory and stages it, as the commit gate will see it.
pub fn stage(tmp: &Fixture, file: &str, text: &str) {
    write(&tmp.mock(file), text);
    common::git_in_dir(&tmp.root, &["add", "-A"]);
}

pub fn commit(tmp: &Fixture) {
    common::git_in_dir(&tmp.root, &["commit", "-q", "-m", "chore: change"]);
}

/// The commit gate (`--commit`) or the push gate (`--strict`) over the repository.
pub fn gate(tmp: &Fixture, flag: &str) -> Output {
    common::mockspace()
        .current_dir(tmp.root.join("mock"))
        .args(["--lint-only", flag, "--scope", "infra"])
        .output()
        .unwrap()
}

pub fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

pub fn taplo_present() -> bool {
    std::process::Command::new("taplo")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// A plain run, which changes and judges no file in particular.
pub fn plain(tmp: &Fixture) -> Output {
    common::mockspace()
        .current_dir(tmp.root.join("mock"))
        .args(["--lint-only", "--scope", "infra"])
        .output()
        .unwrap()
}
