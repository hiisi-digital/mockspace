//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run over a root with the two shipped readers.

use std::path::Path;

use mockspace_facts::{Config, FileRow, RowReader, Run, TableFile, facts};

/// Run over `root` with the config `cfg` (TOML, `""` for the default) and the two shipped readers.
pub fn run(root: &Path, cfg: &str) -> Run {
    let config = Config::from_text(cfg).unwrap();
    let readers: [&dyn RowReader; 2] = [&TableFile, &FileRow];
    facts(root, &config, &readers)
}
