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

use std::collections::{BTreeMap, BTreeSet};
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
            Some(v) => write!(f, "{}={v:?}", self.name),
            None => f.write_str(&self.name),
        }
    }
}

impl Mutant {
    /// A directory name of its own: what is no small letter, digit or underscore is written
    /// as its bytes, so no two mutants share one, nor on a file system that reads two cases
    /// of a letter as one.
    pub fn directory(&self) -> String {
        let written = |text: &str| -> String {
            text.bytes()
                .map(|b| {
                    if b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' {
                        (b as char).to_string()
                    } else {
                        format!("%{b:02x}")
                    }
                })
                .collect()
        };
        match &self.value {
            Some(v) => format!("{}-{}", written(&self.name), written(v)),
            None => written(&self.name),
        }
    }
}

/// The mutants of the members asked about.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Declared {
    pub of:     BTreeMap<String, Vec<Mutant>>,
    /// Those the workspace declares and no member's sources name, which only a run that asks
    /// about every member can tell.
    pub nobody: Vec<Mutant>,
}

impl Declared {
    pub fn count(&self) -> usize {
        self.of.values().map(Vec::len).sum::<usize>() + self.nobody.len()
    }
}

/// Reads the manifests of `members`, and the workspace's at `workspace` where one of them takes
/// its lints. What another member declares is not read, so nothing wrong there is this run's.
pub fn read(graph: &Graph, members: &[String], workspace: &Path) -> Result<Declared, String> {
    let mut out = Declared::default();
    let of_workspace = || {
        in_lints(
            document(workspace)?
                .get("workspace")
                .and_then(|w| w.get("lints")),
        )
        .map_err(|e| format!("{}: {e}", workspace.display()))
    };
    let mut shared: Option<Vec<Mutant>> = None;
    let mut named = BTreeSet::new();
    for name in members {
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
            if shared.is_none() {
                shared = Some(of_workspace()?);
            }
            let words = words_of(&package.dir);
            let mut held = shared.clone().unwrap_or_default();
            held.retain(|m| words.contains(&m.name));
            named.extend(held.iter().cloned());
            held
        } else {
            in_lints(lints).map_err(|e| format!("{}: {e}", manifest.display()))?
        };
        if !mutants.is_empty() {
            out.of.insert(name.clone(), mutants);
        }
    }
    if graph.members.iter().all(|m| members.contains(m)) {
        out.nobody = shared.map_or_else(of_workspace, Ok)?;
        out.nobody.retain(|m| !named.contains(m));
    }
    Ok(out)
}

fn document(manifest: &Path) -> Result<DocumentMut, String> {
    std::fs::read_to_string(manifest)
        .map_err(|e| e.to_string())
        .and_then(|t| t.parse::<DocumentMut>().map_err(|e| e.to_string()))
        .map_err(|e| format!("could not read {}: {e}", manifest.display()))
}

/// Every word of the Rust sources of a package that a mutant could be named by. A directory
/// below it with a manifest of its own is another package's.
fn words_of(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let files = fingerprint::walk_outside(dir);
    let others: Vec<&Path> = files
        .iter()
        .filter(|f| f.file_name().is_some_and(|n| n == "Cargo.toml"))
        .filter_map(|f| f.parent())
        .filter(|d| *d != dir)
        .collect();
    for file in &files {
        if file.extension().is_some_and(|e| e == "rs")
            && !others.iter().any(|d| file.starts_with(d))
            && let Ok(text) = std::fs::read_to_string(file)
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

/// The words of a text that a mutant could be named by.
fn mutant_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| is_mutant(w))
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

/// The string a literal in a declaration stands for.
fn string_of(literal: &str) -> Option<String> {
    if let Some(plain) = units::literal_value(literal) {
        return Some(plain.to_string());
    }
    // The escapes TOML and Rust write alike. One of Rust's alone is not read.
    let doc: DocumentMut = format!("v = {literal}").parse().ok()?;
    doc["v"].as_str().map(str::to_string)
}

/// The mutants of one entry, `cfg(a, b)` or `cfg(a, values("x", none()))`, which is read as
/// the Rust expression it is spelled as. One with no word of a mutant's is not read further.
fn in_check_cfg(entry: &str) -> Result<Vec<Mutant>, String> {
    if mutant_words(entry).next().is_none() {
        return Ok(Vec::new());
    }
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
    let mut values: Option<Vec<Result<Option<String>, String>>> = None;
    for argument in arguments {
        match call(argument) {
            None if argument.kind() == "identifier" => {
                let name = text(argument);
                names.push(name.strip_prefix("r#").unwrap_or(&name).to_string());
            },
            Some((of, given)) if of == "values" => {
                let held = values.get_or_insert_with(Vec::new);
                for v in given {
                    match call(v) {
                        None => {
                            let read = string_of(&text(v)).ok_or_else(unread);
                            held.push(read.map(Some));
                        },
                        // `none()` is the cfg with no value, and `any()` names none to set.
                        Some((of, _)) if of == "none" => held.push(Ok(None)),
                        _ => {},
                    }
                }
            },
            // `any()`: every name is expected and none is declared.
            _ => {},
        }
    }
    names.retain(|n| is_mutant(n));
    // A value of a cfg that is no mutant may be anything.
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let values: Vec<Option<String>> = values.map_or(Ok(vec![None]), |v| v.into_iter().collect())?;
    if values.is_empty() {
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
