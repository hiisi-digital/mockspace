//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repository the gates of references to rows are run on: a registry of a slot and an answer,
//! committed, in a directory of its own with a bare remote beside it, and the runs of the binary
//! over it. Shared by the test binaries of those gates, each of which uses all of it.

use std::path::PathBuf;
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
    common::write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    common::write(&mock.join("mockspace.toml"), CONFIG);
    common::write(
        &mock.join("registry/slots.toml"),
        "[[slot]]\nid = \"display\"\n",
    );
    common::write(
        &mock.join("registry/other.toml"),
        "[[answer]]\nid = \"sway\"\nslot = \"display\"\n",
    );
    for (file, text) in committed {
        common::write(&mock.join(file), text);
    }
    common::git_in_dir(&root, &["add", "-A"]);
    common::git_in_dir(&root, &["commit", "-q", "-m", "chore: base"]);
    Fixture {
        root,
        _dir: dir,
    }
}

/// Writes `file` under the mock directory and stages it, as the commit gate will see it.
pub fn stage(tmp: &Fixture, file: &str, text: &str) {
    common::write(&tmp.mock(file), text);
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

/// A plain run, which changes and judges no file in particular.
pub fn plain(tmp: &Fixture) -> Output {
    common::mockspace()
        .current_dir(tmp.root.join("mock"))
        .args(["--lint-only", "--scope", "infra"])
        .output()
        .unwrap()
}
