//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which mutants the members declare, read from the list the compiler reads.
//!
//! A mutant is a cfg in the `check-cfg` of `unexpected_cfgs` with the word `mutant`
//! in its name. Each value the declaration gives it is a mutant, and a cfg with no
//! values is one. A member that takes the workspace's lints has no list of its own,
//! so a mutant declared there belongs to each such member whose sources name it.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use toml_edit::{DocumentMut, Item};

use crate::suite::graph::Graph;
use crate::suite::{fingerprint, units};

/// One mutant: a cfg, and the value it is set to where it has values.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mutant {
    pub name:  String,
    pub value: Option<String>,
}

/// As the compiler's `--cfg` takes it.
impl fmt::Display for Mutant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.value {
            Some(v) => write!(f, "{}=\"{v}\"", self.name),
            None => f.write_str(&self.name),
        }
    }
}

impl Mutant {
    /// A directory name of its own: what is no letter, digit or underscore is written as
    /// its bytes, so no two mutants share one.
    pub fn directory(&self) -> String {
        let mut out = self.name.clone();
        if let Some(v) = &self.value {
            out.push('-');
            for b in v.bytes() {
                if b.is_ascii_alphanumeric() || b == b'_' {
                    out.push(b as char);
                } else {
                    out.push_str(&format!("%{b:02x}"));
                }
            }
        }
        out
    }
}

/// The mutants of the members asked about.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Declared {
    pub of:     BTreeMap<String, Vec<Mutant>>,
    /// Those the workspace declares and no member's sources name.
    pub nobody: Vec<Mutant>,
}

impl Declared {
    pub fn count(&self) -> usize {
        self.of.values().map(Vec::len).sum()
    }
}

/// Reads the manifests of `members`, and the workspace's at `workspace` for those that take
/// its lints.
pub fn read(graph: &Graph, members: &[String], workspace: &Path) -> Result<Declared, String> {
    let mut out = Declared::default();
    let shared = in_lints(
        document(workspace)?
            .get("workspace")
            .and_then(|w| w.get("lints")),
    )
    .map_err(|e| format!("{}: {e}", workspace.display()))?;
    let mut named = vec![false; shared.len()];
    for name in &graph.members {
        let Some(package) = graph.packages.get(name) else {
            continue;
        };
        let manifest = package.dir.join("Cargo.toml");
        let doc = document(&manifest)?;
        let lints = doc.get("lints");
        let takes = lints
            .and_then(|l| l.get("workspace"))
            .and_then(Item::as_bool)
            == Some(true);
        let mutants = if takes {
            let words = words_of(&package.dir);
            let mut held = Vec::new();
            for (i, m) in shared.iter().enumerate() {
                if words.contains(&m.name) {
                    named[i] = true;
                    held.push(m.clone());
                }
            }
            held
        } else {
            in_lints(lints).map_err(|e| format!("{}: {e}", manifest.display()))?
        };
        if !mutants.is_empty() && members.contains(name) {
            out.of.insert(name.clone(), mutants);
        }
    }
    out.nobody = shared
        .into_iter()
        .zip(named)
        .filter_map(|(m, named)| (!named).then_some(m))
        .collect();
    Ok(out)
}

fn document(manifest: &Path) -> Result<DocumentMut, String> {
    std::fs::read_to_string(manifest)
        .map_err(|e| e.to_string())
        .and_then(|t| t.parse::<DocumentMut>().map_err(|e| e.to_string()))
        .map_err(|e| format!("could not read {}: {e}", manifest.display()))
}

/// Every word of the Rust sources of a package.
fn words_of(dir: &Path) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for file in fingerprint::walk_outside(dir) {
        if file.extension().is_some_and(|e| e == "rs")
            && let Ok(text) = std::fs::read_to_string(&file)
        {
            out.extend(
                text.split(|c: char| !c.is_alphanumeric() && c != '_')
                    .filter(|w| is_mutant(w))
                    .map(str::to_string),
            );
        }
    }
    out
}

/// The mutants of a `[lints]` table.
fn in_lints(lints: Option<&Item>) -> Result<Vec<Mutant>, String> {
    let mut out = Vec::new();
    let listed = lints
        .and_then(|l| l.get("rust"))
        .and_then(|r| r.get("unexpected_cfgs"))
        .and_then(|u| u.get("check-cfg"))
        .and_then(Item::as_array);
    for entry in listed.into_iter().flatten().filter_map(|v| v.as_str()) {
        out.extend(in_check_cfg(entry)?);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Whether one of the words the underscores of a cfg's name divide it into is `mutant`.
fn is_mutant(name: &str) -> bool {
    name.split('_').any(|w| w == "mutant")
}

/// The name a call calls and its arguments, where a node is a call.
fn called<'t>(
    node: tree_sitter::Node<'t>,
    source: &[u8],
) -> Option<(String, Vec<tree_sitter::Node<'t>>)> {
    if node.kind() != "call_expression" {
        return None;
    }
    let name = node
        .child_by_field_name("function")?
        .utf8_text(source)
        .ok()?;
    let arguments = node.child_by_field_name("arguments")?;
    let mut at = arguments.walk();
    Some((
        name.to_string(),
        arguments.named_children(&mut at).collect(),
    ))
}

/// The mutants of one entry, `cfg(a, b)` or `cfg(a, values("x", none()))`, which is read as
/// the Rust expression it is spelled as.
fn in_check_cfg(entry: &str) -> Result<Vec<Mutant>, String> {
    let source = format!("const _: () = {entry};");
    let unread = || format!("`{entry}` in check-cfg could not be read");
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|_| unread())?;
    let tree = parser.parse(&source, None).ok_or_else(unread)?;
    if tree.root_node().has_error() {
        return Err(unread());
    }
    let bytes = source.as_bytes();
    let text = |n: tree_sitter::Node| n.utf8_text(bytes).unwrap_or_default().to_string();
    let call = |n| called(n, bytes);
    let whole = tree
        .root_node()
        .named_child(0)
        .and_then(|c| c.child_by_field_name("value"));
    let Some((of, arguments)) = whole.and_then(call) else {
        return Err(unread());
    };
    if of != "cfg" {
        return Err(unread());
    }
    let mut names = Vec::new();
    let mut values: Option<Vec<Option<String>>> = None;
    for argument in arguments {
        match call(argument) {
            None if argument.kind() == "identifier" => names.push(text(argument)),
            Some((of, given)) if of == "values" => {
                let held = values.get_or_insert_with(Vec::new);
                for v in given {
                    match call(v) {
                        None => {
                            let text = text(v);
                            let read = units::literal_value(&text).ok_or_else(unread)?;
                            held.push(Some(read.to_string()));
                        },
                        // `none()` is the cfg with no value, and `any()` names none to set.
                        Some((of, _)) if of == "none" => held.push(None),
                        _ => {},
                    }
                }
            },
            // `any()`: every name is expected and none is declared.
            _ => {},
        }
    }
    names.retain(|n| is_mutant(n));
    let values = values.unwrap_or_else(|| vec![None]);
    if values.is_empty() && !names.is_empty() {
        return Err(format!(
            "`{entry}` in check-cfg names a mutant and no value to set it to"
        ));
    }
    Ok(names
        .iter()
        .flat_map(|name| {
            values.iter().map(|value| {
                Mutant {
                    name:  name.clone(),
                    value: value.clone(),
                }
            })
        })
        .collect())
}

#[cfg(test)]
#[path = "declared_tests.rs"]
mod tests;
