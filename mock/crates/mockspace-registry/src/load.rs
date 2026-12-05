//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// Render a `toml_edit` value as the plain string the tooling stores. Arrays
/// join with a comma so a multi-valued field still greps and still renders.
fn value_to_string(v: &toml_edit::Item) -> String {
    match v {
        toml_edit::Item::Value(toml_edit::Value::String(s)) => s.value().to_string(),
        toml_edit::Item::Value(toml_edit::Value::Integer(i)) => i.value().to_string(),
        toml_edit::Item::Value(toml_edit::Value::Boolean(b)) => b.value().to_string(),
        toml_edit::Item::Value(toml_edit::Value::Float(f)) => f.value().to_string(),
        toml_edit::Item::Value(toml_edit::Value::Array(a)) => {
            a.iter()
                .map(|e| {
                    e.as_str()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| e.to_string().trim().to_string())
                })
                .collect::<Vec<_>>()
                .join(", ")
        },
        other => other.to_string().trim().to_string(),
    }
}

/// Load every registry row declared under `<mock>/registry/`, from the directory, or say why it
/// could not be read: a directory that cannot be walked is an error, never a registry with no rows.
///
/// Rows whose namespace is not declared are skipped rather than rejected: a
/// project may keep unrelated TOML in the tree, and refusing to start over an
/// unknown key would be the wrong failure. This is the directory form every project
/// has had; [`load_registry_from`] takes the stores a project declares, and is what
/// the engine itself calls.
pub fn load_registry_in_dir(
    mock_dir: &Path,
    kinds: &Kinds,
) -> Result<Registry, RegistryStoreError> {
    load_registry_from(&RegistryStores::directory(mock_dir), kinds, None)
}

/// Load the rows of the namespaces in `wanted` only, or every row when it is `None`, from
/// `stores`.
///
/// A file whose text never writes a `[[key]]` header of a wanted namespace is not parsed at
/// all, which is where the time goes on a registry holding one very large namespace. Such a
/// file is also left out of `files_read`, because it was not read as registry data.
pub fn load_registry_from(
    stores: &RegistryStores,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
) -> Result<Registry, RegistryStoreError> {
    let mut files = Vec::new();
    for rel in stores.files()? {
        let text = stores
            .read(&rel)?
            .and_then(|bytes| String::from_utf8(bytes).ok());
        files.push((rel, text));
    }
    Ok(rows_of_texts(stores.root(), files, kinds, wanted))
}

/// The rows of `files`, each a path under the registry `root` and its text (`None` for a
/// file that could not be read as text). The one place a registry's text becomes rows, so
/// what the writer checks is what the loader would load.
pub(crate) fn rows_of_texts(
    root: &Path,
    files: Vec<(String, Option<String>)>,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
) -> Registry {
    let mut reg = Registry::default();
    let known: BTreeSet<&str> = kinds.iter().map(|k| k.name.as_str()).collect();
    let source_of = |rel: &str| {
        rel.split('/')
            .fold(root.to_path_buf(), |p, part| p.join(part))
    };
    let all_files: Vec<PathBuf> = files.iter().map(|(r, _)| source_of(r)).collect();
    let mut read = Vec::new();
    let needles: Vec<String> = wanted
        .map(|w| w.iter().map(|k| format!("[[{k}]]")).collect())
        .unwrap_or_default();

    for (rel, text) in files {
        let path = source_of(&rel);
        let Some(text) = text else {
            continue;
        };
        // A header written with inner spaces (`[[ key ]]`) is valid TOML and the needle does
        // not find it, so such a file is parsed rather than skipped. A kind is named folded, and
        // its header may be written in the host's naming, so the text is folded as well.
        let folded = if wanted.is_some() { text.replace('-', "_") } else { String::new() };
        if wanted.is_some()
            && !needles.iter().any(|n| folded.contains(n.as_str()))
            && !text.contains("[[ ")
        {
            continue;
        }
        read.push(path.clone());
        let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else {
            eprintln!("  registry: {} is not valid TOML, skipped", path.display());
            continue;
        };

        for (written, item) in doc.iter() {
            let key = &crate::typed::fold_name(written);
            if !known.contains(key.as_str()) || wanted.is_some_and(|w| !w.contains(key)) {
                continue;
            }
            let Some(tables) = item.as_array_of_tables() else {
                continue;
            };
            for table in tables.iter() {
                let Some(slug) = table.get("id").and_then(|v| v.as_str()) else {
                    eprintln!(
                        "  registry: a [[{key}]] row in {} has no id, skipped",
                        path.display()
                    );
                    continue;
                };
                let mut fields = BTreeMap::new();
                for (fk, fv) in table.iter() {
                    if let toml_edit::Item::Value(toml_edit::Value::Datetime(d)) = fv {
                        reg.unquoted_times.push(UnquotedTime {
                            row:    format!("{key}::{slug}"),
                            field:  fk.to_string(),
                            text:   d.value().to_string(),
                            source: path.clone(),
                        });
                    }
                    fields.insert(fk.to_string(), value_to_string(fv));
                }
                let row = RegistryRow {
                    slug: slug.to_string(),
                    namespace: key.to_string(),
                    source: path.clone(),
                    fields,
                };
                let qualified = row.qualified();
                // The first file in walk order keeps the key path. The walk is sorted by name at
                // every directory, so which file is first does not depend on the filesystem, and
                // the `duplicate-id` finding is what reports the other files.
                if let Some(existing) = reg.rows.get(&qualified) {
                    reg.duplicates
                        .entry(qualified)
                        .or_insert_with(|| vec![existing.source.clone()])
                        .push(path.clone());
                    continue;
                }
                reg.by_namespace
                    .entry(key.to_string())
                    .or_default()
                    .push(qualified.clone());
                reg.rows.insert(qualified, row);
            }
        }
    }
    // A namespace lists its rows by key path. The order the loader met them in is the order of
    // the files and of the rows within each, which is where they happen to be written, and an
    // answer that changes when a file is split, merged, renamed or moved is an identity that
    // includes the file.
    for ids in reg.by_namespace.values_mut() {
        ids.sort();
    }
    // Unfiltered, the population is every file the walk met, readable or not.
    reg.files_read = if wanted.is_none() { all_files } else { read };
    reg
}

/// The names in `text` that are declared namespace keys.
///
/// A name runs over letters, digits, `_` and `-`, so a key such as `ikiuni-renderer` is one
/// name. Anything else ends it.
fn namespace_names_in(text: &str, keys: &BTreeSet<&str>) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .map(crate::typed::fold_name)
        .filter(|t| keys.contains(t.as_str()))
        .collect()
}

/// Load only what the reference expression `expr` can read, which is the namespaces it names
/// and every namespace those reach.
///
/// Reaching is followed to a fixed point, over two edges: a field typed as another namespace,
/// and a name of a declared namespace written in the text of a loaded row, where a reference
/// to it would sit. An expression asking what refers to or rests on a row (`refsto`,
/// `sourcesof`) can be answered by any row, so it loads all of them.
/// The rows an expression reads, from `stores`: only the namespaces it names, and those they refer to.
pub fn load_registry_for_expr_from(
    stores: &RegistryStores,
    kinds: &Kinds,
    expr: &str,
) -> Result<Registry, RegistryStoreError> {
    if expr.contains("refsto") || expr.contains("sourcesof") {
        return load_registry_from(stores, kinds, None);
    }
    let keys: BTreeSet<&str> = kinds.iter().map(|k| k.name.as_str()).collect();
    let ref_fields = super::model::reference_fields(kinds);
    let mut wanted: BTreeSet<String> = namespace_names_in(expr, &keys).into_iter().collect();
    loop {
        let reg = load_registry_from(stores, kinds, Some(&wanted))?;
        let mut reach: BTreeSet<String> = BTreeSet::new();
        for k in kinds.iter().filter(|k| wanted.contains(&k.name)) {
            for f in &k.fields {
                let Scalar::Row(target) = &f.ty.scalar else { continue };
                if keys.contains(target.as_str()) {
                    reach.insert(target.to_string());
                }
            }
        }
        for row in reg.rows.values() {
            let refs = ref_fields.get(&row.namespace);
            for (field, text) in &row.fields {
                // A `ref` field holds `namespace::slug` bare, with no `{{ }}` around it.
                if text.contains("{{") || refs.is_some_and(|r| r.contains(field)) {
                    reach.extend(namespace_names_in(text, &keys).into_iter());
                }
            }
        }
        if reach.is_subset(&wanted) {
            return Ok(reg);
        }
        wanted.extend(reach);
    }
}

/// The registry of a project, from the stores its config declares: the directory unless it mounts a ref.
pub fn load_registry_for(cfg: &dyn RegistryEnv) -> Result<Registry, RegistryStoreError> {
    let (kinds, _) = Kinds::from_layers(&cfg.declarations());
    load_registry_from(&cfg.registry_stores()?, &kinds, None)
}
