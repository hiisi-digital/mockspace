//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tree of table files of rows, read as the header of each table says, and the config that
//! reads it. The rows are the rows `declared_tree` has under declared kinds.

use std::fs;
use std::path::Path;

/// Write the tree and its `cfg.toml` under `root`.
pub fn today_tree(root: &Path) {
    write(
        root,
        "cfg.toml",
        "reference_fields = [\"cites\", \"needs\", \"part_of\"]\n\
         citation_prefixes = [\"notes/\"]\n\n\
         [[source]]\nunder = \"reg\"\n\n\
         [[root]]\nname = \"mock\"\nunder = \"mock\"\n",
    );
    write(
        root,
        "reg/a.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"the first\"\ncites = [\"second\"]\nneeds = \"second\"\n\n\
         [[tenet]]\nid = \"second\"\nwhat = \"see notes/202612011200_plan/README.md for it\"\n\n\
         [[tenet]]\nid = \"third::deep\"\nwhat = \"a row whose key is a path\"\n",
    );
    write(
        root,
        "reg/b.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"first\"\nsee = \"tenet::third::deep\"\nrelated = [\"tenet::first\", \
         \"mock::t202612011200_plan::readme\"]\n",
    );
    write(root, "notes/202612011200_plan/README.md", "# a plan\n");
    write(root, "mock/t202612011200_plan.md", "# a plan\n");
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
