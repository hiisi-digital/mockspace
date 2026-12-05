//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows of `today_tree` as a tree whose kinds are declared, in other files, and the config
//! that declares them.

use std::fs;
use std::path::Path;

/// Write the tree and its `cfg.toml` under `root`.
pub fn declared_tree(root: &Path) {
    write(
        root,
        "cfg.toml",
        "space = \"here\"\n\
         citation_prefixes = [\"notes/\"]\n\n\
         [registry]\ndir = \"registry\"\n\n\
         [[registry.namespace]]\nkey = \"tenet\"\n\
         [[registry.namespace.field]]\nname = \"what\"\ntype = \"string\"\n\
         [[registry.namespace.field]]\nname = \"cites\"\ntype = \"tenet[]\"\n\
         [[registry.namespace.field]]\nname = \"needs\"\ntype = \"tenet\"\n\n\
         [[registry.namespace]]\nkey = \"ticket\"\n\
         [[registry.namespace.field]]\nname = \"part_of\"\ntype = \"tenet\"\n\
         [[registry.namespace.field]]\nname = \"see\"\ntype = \"ref\"\n\
         [[registry.namespace.field]]\nname = \"related\"\ntype = \"ref[]\"\n\n\
         [[root]]\nname = \"mock\"\nunder = \"mock\"\n",
    );
    write(
        root,
        "registry/tenets.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"the first\"\ncites = [\"second\"]\nneeds = \"second\"\n\n\
         [[tenet]]\nid = \"second\"\nwhat = \"see notes/202612011200_plan/README.md for it\"\n\n\
         [[tenet]]\nid = \"third::deep\"\nwhat = \"a row whose key is a path\"\n",
    );
    write(
        root,
        "registry/tickets.toml",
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
