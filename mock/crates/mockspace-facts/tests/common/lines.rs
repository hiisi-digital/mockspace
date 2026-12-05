//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The lines of a run that refused nothing.

use std::path::Path;

use crate::helper_run::run;

/// The lines of a run over `root`.
pub fn lines(root: &Path, cfg: &str) -> Vec<String> {
    let run = run(root, cfg);
    assert!(run.refusals.is_empty(), "refused: {:?}", run.refusals);
    run.facts.iter().map(|f| f.line()).collect()
}
