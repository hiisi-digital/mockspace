//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The world the registry-on-a-ref tests share: a bare remote, clones of it that mount the
//! `ticket` directory on a ref or keep it in the tree, and the small helpers they read rows with.

use std::path::PathBuf;

use mockspace_store::test_support::Remote;
use mockspace_store::{RefPair, RefStore, RetryPolicy};

use super::*;

pub const CONFIG: &str = r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "ticket"
title = "Tickets"
description = "Work to do."

[[registry.namespace.field]]
name = "title"
type = "string"
required = true
description = "What."

[[registry.namespace.field]]
name = "answers"
type = "string[]"
description = "What was said."
"#;

pub const STORE_DECL: &str = "\n[[registry.store]]\ndir = \"ticket\"\n";

/// A bare remote and any number of clones of it, each a project with the config above.
pub struct World {
    pub remote: Remote,
    pub tmp:    PathBuf,
}

pub const TICKET_REF: &str = "refs/heads/mock/registry/ticket";

impl World {
    pub fn new() -> Self {
        let remote = Remote::new();
        let tmp = remote.tmp.path().to_path_buf();
        Self {
            remote,
            tmp,
        }
    }

    /// The root of a clone whose project mounts `ticket` on the ref (`mounted`) or keeps it in
    /// the tree, its config written.
    pub fn project(&self, name: &str, mounted: bool) -> PathBuf {
        let root = self.remote.clone_dir(name);
        let config = format!("{CONFIG}{}", if mounted { STORE_DECL } else { "" });
        std::fs::write(root.join("mock/mockspace.toml"), config).unwrap();
        root
    }

    /// Such a clone, as the registry reads it.
    pub fn env_of(&self, name: &str, mounted: bool) -> Env {
        let root = self.project(name, mounted);
        let cfg = Env::from_dir(&root.join("mock")).unwrap();
        cfg
    }

    pub fn remote_ref(&self) -> Option<String> {
        self.remote.tip(TICKET_REF)
    }

    pub fn remote_file(&self, path: &str) -> Option<String> {
        self.remote.file(TICKET_REF, path)
    }
}
/// The ref-mounted stores of `cfg`, with no waiting between attempts.
pub fn stores(cfg: &dyn RegistryEnv) -> RegistryStores {
    let pair = RefPair::branch_form("registry/ticket").unwrap();
    let store =
        RefStore::new(cfg.repo_root(), "origin", pair).with_retry(RetryPolicy::immediate(4));
    RegistryStores::directory(cfg.mock_dir())
        .mount("ticket", Box::new(store))
        .unwrap()
}

pub fn row(id: &str, title: &str) -> String {
    format!("[[ticket]]\nid = \"{id}\"\ntitle = \"{title}\"\n\n")
}

pub fn put(rel: &str, text: &str) -> Vec<(String, Option<Vec<u8>>)> {
    vec![(rel.to_string(), Some(text.as_bytes().to_vec()))]
}

pub fn ids(reg: &Registry<Closed>) -> Vec<String> {
    TextView::of(reg).ids().map(String::from).collect()
}

/// A layer of declarations, as its text, declaring as a string each field a row of `view` writes
/// that `kinds` does not declare on the row's kind, and the kind where `kinds` has none: what a test
/// that holds rows as text adds to its declarations so the rows read as written.
pub fn declarations_for(view: &TextView, kinds: &Kinds) -> String {
    let mut wanted: std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> =
        Default::default();
    for row in view.rows() {
        let declared = kinds.get(&row.kind);
        let missing = row
            .fields
            .keys()
            .filter(|f| declared.and_then(|k| k.field(f)).is_none());
        wanted
            .entry(&row.kind)
            .or_default()
            .extend(missing.map(String::as_str));
    }
    let mut out = String::new();
    for (kind, fields) in wanted {
        out.push_str(&format!("[[registry.namespace]]\nkey = \"{kind}\"\n"));
        for field in fields {
            out.push_str(&format!(
                "[[registry.namespace.field]]\nname = \"{field}\"\ntype = \"string\"\n"
            ));
        }
    }
    out
}

/// `view` with each field `kinds` requires and a row leaves out written, as the row's key.
pub fn filled(view: &TextView, kinds: &Kinds) -> TextView {
    let mut out = view.clone();
    for row in view.rows() {
        let mut row = row.clone();
        for f in kinds
            .get(&row.kind)
            .into_iter()
            .flat_map(|k| k.fields.iter())
        {
            if f.required && !row.fields.contains_key(&f.name) {
                row.fields.insert(f.name.clone(), row.key.clone());
            }
        }
        out.insert(row);
    }
    out
}

/// The rows of `view` written as the table files they say they were read from, `t.toml` for a row
/// that names none, and read back against `kinds`, closed: a test that holds its rows as text
/// renders and checks them through the registry they stand for. A field `kinds` declares as a list
/// is written as a list of the items its text joins.
pub fn closed_of_view(view: &TextView, kinds: &Kinds) -> Registry<Closed> {
    let quoted = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut files: std::collections::BTreeMap<String, String> = Default::default();
    for row in view.rows() {
        let source = row.source.display().to_string();
        let name = if source.is_empty() { "t.toml".to_string() } else { source };
        let file = files.entry(name).or_default();
        file.push_str(&format!("[[{}]]\nid = {}\n", row.kind, quoted(&row.key)));
        for (name, value) in &row.fields {
            let list = kinds
                .get(&row.kind)
                .and_then(|k| k.field(name))
                .is_some_and(|f| f.ty.list);
            if list {
                let items: Vec<String> = value
                    .split(", ")
                    .filter(|i| !i.trim().is_empty())
                    .map(|i| quoted(i.trim()))
                    .collect();
                file.push_str(&format!("{name} = [{}]\n", items.join(", ")));
            } else {
                file.push_str(&format!("{name} = {}\n", quoted(value)));
            }
        }
        file.push('\n');
    }
    let mut reg = Registry::new(kinds.clone());
    for (name, file) in &files {
        reg.gather(&Origin::Own, &Table, name, file.as_bytes());
    }
    reg.close()
}
