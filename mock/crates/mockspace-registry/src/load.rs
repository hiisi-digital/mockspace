//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// Load every registry row declared under `<mock>/registry/`, from the directory, or say why it
/// could not be read: a directory that cannot be walked is an error, never a registry with no rows.
///
/// This is the directory form every project has had; [`load_registry_from`] takes the stores a
/// project declares, and is what the engine itself calls.
pub fn load_registry_in_dir(
    mock_dir: &Path,
    kinds: &Kinds,
) -> Result<Registry<Closed>, RegistryStoreError> {
    load_registry_from(&RegistryStores::directory(mock_dir), kinds, None)
}

/// Gather the rows of the kinds in `wanted` only, or every row when it is `None`, from `stores`,
/// through the carrier of table files, and close the registry.
///
/// A file whose text never writes a `[[key]]` header of a wanted kind is passed over before it
/// reaches the carrier, which is where the time goes on a registry holding one very large kind.
pub fn load_registry_from(
    stores: &RegistryStores,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
) -> Result<Registry<Closed>, RegistryStoreError> {
    let mut files = Vec::new();
    for rel in stores.files()? {
        let bytes = stores.read(&rel)?;
        files.push((rel, bytes));
    }
    Ok(gathered(stores.root(), files, kinds, wanted))
}

/// The registry of `files`, each a path under the registry `root` and its bytes (`None` for a file
/// that could not be read), gathered under the space's own origin and closed. The one place a
/// registry's files become rows, so what the writer reads back is what the loader would load.
///
/// A row's place names its file joined to `root`, as a finding points at it.
pub(crate) fn gathered(
    root: &Path,
    files: Vec<(String, Option<Vec<u8>>)>,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
) -> Registry<Closed> {
    let needles: Vec<String> = wanted
        .map(|w| w.iter().map(|k| format!("[[{k}]]")).collect())
        .unwrap_or_default();
    let mut reg = Registry::new(kinds.clone());
    for (rel, bytes) in files {
        let Some(bytes) = bytes else { continue };
        if wanted.is_some() {
            // A header written with inner spaces (`[[ key ]]`) is valid TOML and the needle does
            // not find it, so such a file is read rather than passed over. A kind is named folded,
            // and its header may be written in the host's naming, so the text is folded as well.
            let folded = String::from_utf8_lossy(&bytes).replace('-', "_");
            if !needles.iter().any(|n| folded.contains(n.as_str())) && !folded.contains("[[ ") {
                continue;
            }
        }
        let place = rel
            .split('/')
            .fold(root.to_path_buf(), |p, part| p.join(part));
        reg.gather(&Origin::Own, &Table, &place.to_string_lossy(), &bytes);
    }
    reg.close()
}

/// The names in `text` that are declared kinds, folded.
///
/// A name runs over letters, digits, `_` and `-`, so a key such as `ikiuni-renderer` is one
/// name. Anything else ends it.
fn namespace_names_in(text: &str, keys: &BTreeSet<&str>) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .map(crate::typed::fold_name)
        .filter(|t| keys.contains(t.as_str()))
        .collect()
}

/// Load only what the reference expression `expr` can read, which is the kinds it names and every
/// kind those reach.
///
/// Reaching is followed to a fixed point, over two edges: a field typed as another kind, and a
/// name of a declared kind written in the text of a loaded row, where a reference to it would sit.
/// An expression asking what refers to or rests on a row (`refsto`, `sourcesof`) can be answered
/// by any row, so it loads all of them.
pub fn load_registry_for_expr_from(
    stores: &RegistryStores,
    kinds: &Kinds,
    expr: &str,
) -> Result<Registry<Closed>, RegistryStoreError> {
    if expr.contains("refsto") || expr.contains("sourcesof") {
        return load_registry_from(stores, kinds, None);
    }
    let keys: BTreeSet<&str> = kinds.iter().map(|k| k.name.as_str()).collect();
    let ref_fields = super::model::reference_fields(kinds);
    let mut wanted: BTreeSet<String> = namespace_names_in(expr, &keys);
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
        for row in TextView::of(&reg).rows.values() {
            let refs = ref_fields.get(&row.kind);
            for (field, text) in &row.fields {
                // A `ref` field holds `kind::key` bare, with no `{{ }}` around it.
                if text.contains("{{") || refs.is_some_and(|r| r.contains(field)) {
                    reach.extend(namespace_names_in(text, &keys));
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
pub fn load_registry_for(cfg: &dyn RegistryEnv) -> Result<Registry<Closed>, RegistryStoreError> {
    let (kinds, _) = Kinds::from_layers(&cfg.declarations());
    load_registry_from(&cfg.registry_stores()?, &kinds, None)
}
