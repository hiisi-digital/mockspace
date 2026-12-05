//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A small tree to run over, and the config that reads it.

use std::path::Path;

use crate::helper_write::write;

/// A config that reads `reg` as table files, with the references and citations a test plants.
pub const CFG: &str = r#"
reference_fields = ["needs", "part_of"]
reference_markers = ["for: "]
citation_prefixes = ["notes/", "work/"]

[[source]]
under = "reg"

[[root]]
name = "mock"
under = "mock"
"#;

/// A small tree: two files of rows and the documents they cite.
pub fn sample(root: &Path) {
    write(
        root,
        "reg/a.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"the first\"\ncites = [\"second\"]\nneeds = \"second\"\n\n\
         [[tenet]]\nid = \"second\"\nwhat = \"see notes/202612011200_plan/README.md:12 for it\"\n",
    );
    write(
        root,
        "reg/b.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"first\"\nrelated = [\"tenet::first\", \"mock::research::t202612011200_plan::readme\"]\n",
    );
    write(root, "notes/202612011200_plan/README.md", "# a plan\n");
    write(root, "mock/research/202612011200_plan.md", "# a plan\n");
}
