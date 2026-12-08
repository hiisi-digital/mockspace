//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The copy of the generated lint crate a test run of one worktree reads.
//!
//! The crate in the key directory is shared by every worktree of the repo at the same revisions,
//! and every run that loads the lints writes it, a test run included, so a test run reading it in
//! place would run whatever a peer's lint run wrote last. A run that wrote the crate in its hold of
//! the key directory's lock therefore writes a copy beside the worktree's target, at
//! `<mock>/target/mockspace-lints/crate/`, from the three files cargo needs (`Cargo.toml`,
//! `Cargo.lock`, `src/lib.rs`). The copy is the run's own: nothing but another run of this
//! worktree writes it, and the tests of it are run with `--locked`, so cargo never rewrites the
//! lock the library was built against.
//!
//! The copy is also a package of its own: the key directory's name and the worktree's mark after
//! it. Cargo names a path package's build by its name, version and path from its own root, which
//! is the same for every worktree's copy, so under one target directory (an inherited
//! `CARGO_TARGET_DIR`) two copies of one name would be one build, and the worktree tested second
//! would be found fresh from the first's binary and run the first's lints.
//!
//! A copy is written only where the key directory holds a lock, since the lock the library stands
//! on cannot otherwise be named, and a copy without it would be resolved afresh.

use std::path::{Path, PathBuf};

use crate::build_dir::{LINT_CRATE, ensure_under_target};
use crate::custom_lints::write_if_changed;

/// The directory of the copy, under `<mock>/target/mockspace-lints/`.
pub(crate) const COPY_DIR: &str = "crate";

/// Where the copy of `mock_dir`'s worktree sits.
pub(crate) fn copy_dir(mock_dir: &Path) -> PathBuf {
    crate::build_dir::lint_crate_dir(mock_dir).join(COPY_DIR)
}

/// The package name of the copy of `mock_dir`'s worktree: the key directory's, and the worktree's
/// own mark after it. FNV-1a, since the name lives in a lock that outlives the binary.
pub(crate) fn copy_name(gen_dir: &Path, mock_dir: &Path) -> String {
    let mark = crate::pack_pin::fnv1a(mock_dir.display().to_string().as_bytes());
    format!("{}-{mark:016x}", super::gen_crate_name(gen_dir))
}

/// Whether a load leaves a copy: a whole run (no `scope`) of a repo with at least one lint file.
/// A build cut to one tool holds no lint module, so a copy of it would be a green test run over no
/// lints and would replace the whole run's copy the test run reads.
pub(crate) fn wanted(scope: Option<&str>, lint_files: &[String]) -> bool {
    scope.is_none() && !lint_files.is_empty()
}

/// Write the copy of the crate in `gen_dir`, which the caller holds the lock of, and answer where
/// it is: `None`, with nothing written, where `gen_dir` holds no `Cargo.lock`.
///
/// Each file is written only where its text changed, so cargo's freshness check holds across runs
/// that change nothing.
pub(crate) fn write_copy(gen_dir: &Path, mock_dir: &Path) -> Result<Option<PathBuf>, String> {
    #[cfg(test)]
    super::store::knobs::run_at_copy(gen_dir);
    let lock = gen_dir.join("Cargo.lock");
    let Ok(lock_text) = std::fs::read_to_string(&lock) else {
        return Ok(None);
    };
    // The copy is a package of its own. Cargo names a path package's build by its name, version
    // and path from its own root, so two worktrees' copies, each a root with the same name, would
    // be one build under a target directory they share (an inherited `CARGO_TARGET_DIR`), and the
    // one tested second would be found fresh from the other's binary and run the other's lints.
    let own = copy_name(gen_dir, mock_dir);
    let key = super::gen_crate_name(gen_dir);
    let named =
        |text: &str| text.replace(&format!("name = \"{key}\""), &format!("name = \"{own}\""));
    let manifest = named(&read(&gen_dir.join("Cargo.toml"))?);
    let lock_text = named(&lock_text);
    let lib = read(&gen_dir.join("src").join("lib.rs"))?;
    ensure_under_target(mock_dir, &[LINT_CRATE]);
    let dir = copy_dir(mock_dir);
    std::fs::create_dir_all(dir.join("src"))
        .map_err(|e| format!("could not create {}: {e}", dir.join("src").display()))?;
    write_if_changed(&dir.join("Cargo.toml"), &manifest)?;
    write_if_changed(&dir.join("Cargo.lock"), &lock_text)?;
    write_if_changed(&dir.join("src").join("lib.rs"), &lib)?;
    Ok(Some(dir))
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("could not read {}: {e}", path.display()))
}
