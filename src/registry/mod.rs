//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The engine's side of the registry.
//!
//! The registry is the crate `mockspace-registry`: rows, their loading, checking, resolving and
//! writing, usable without this engine. What is here is what the engine adds to it: its config
//! as the environment the registry reads, the link a `crates::<name>` reference renders as, the
//! view a lint is handed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub use mockspace_registry::*;

use crate::config::Config;

impl RegistryEnv for Config {
    fn repo_root(&self) -> &Path {
        &self.repo_root
    }

    fn mock_dir(&self) -> &Path {
        &self.mock_dir
    }

    fn docs_dir(&self) -> &Path {
        &self.docs_dir
    }

    fn declarations(&self) -> Vec<Layer<'_>> {
        vec![Layer {
            label: &self.registry_declarations.0,
            text:  &self.registry_declarations.1,
        }]
    }

    fn stores(&self) -> &[RefDecl] {
        &self.registry_stores
    }

    fn roots(&self) -> &BTreeMap<String, String> {
        &self.registry_roots
    }

    fn frozen_roots(&self) -> &BTreeSet<String> {
        &self.frozen_roots
    }

    fn prose_roots(&self) -> &BTreeMap<String, String> {
        &self.prose_roots
    }

    fn internal_roots(&self) -> &BTreeSet<String> {
        &self.internal_roots
    }

    fn space(&self) -> Option<&str> {
        Some(&self.project_name)
    }

    /// Accepts the short name or the full directory name, since the prefix is stable and
    /// repeating it at every reference buys nothing.
    fn crate_link(&self, name: &str, docs_dir: &Path) -> Option<String> {
        let cfg = self;
        let dir = self
            .crate_named(name)?
            .file_name()?
            .to_string_lossy()
            .into_owned();
        let short = dir
            .strip_prefix(&format!("{}-", cfg.crate_prefix))
            .unwrap_or(&dir)
            .to_string();
        // Look the name up rather than glob for it. The docs directory is cleaned
        // at the start of a run and refilled during it, so a glob answers "has this
        // been written yet" rather than "what is this crate's document", and a
        // reference from a crate rendered early to one rendered later resolved to
        // nothing at all.
        if let Some(file) = cfg.doc_index.crate_doc(&short) {
            return Some(format!("[{short}]({}{file})", cfg.doc_link_prefix));
        }
        // Fall back to the glob for a caller that has not computed the map, which
        // is every test and any path that resolves before generation.
        let stem = short.to_uppercase().replace('-', "_");
        let file = fs::read_dir(docs_dir)
            .ok()?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .find(|f| f.ends_with(&format!("{stem}.md")))?;
        Some(format!("[{short}]({file})"))
    }

    fn crate_dir(&self, name: &str) -> Option<PathBuf> {
        self.crate_named(name)
    }
}

impl Config {
    /// The directory of the crate a reference names. A reference spells the name in the
    /// standard's character set, so `my_crate` reaches the directory `my-crate`, and the short
    /// name reaches the prefixed one. Exact first, across every source directory, because the
    /// expression names a crate and not a group.
    fn crate_named(&self, name: &str) -> Option<PathBuf> {
        let prefixed = mockspace_refnames::fold(&self.crate_prefix).map(|p| format!("{p}_{name}"));
        [Some(name.to_string()), prefixed]
            .into_iter()
            .flatten()
            .find_map(|want| {
                self.src_dirs.iter().find_map(|d| {
                    let mut dirs: Vec<PathBuf> = fs::read_dir(d)
                        .ok()?
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| p.is_dir())
                        .collect();
                    dirs.sort();
                    dirs.into_iter().find(|p| {
                        p.file_name().is_some_and(|n| {
                            mockspace_refnames::fold(&n.to_string_lossy())
                                .is_some_and(|f| f == want.as_str())
                        })
                    })
                })
            })
    }
}

/// The flattened, reverse-edged view a lint or a tool checks the registry with.
///
/// Built here rather than in the lint crate because computing the reverse edges needs the
/// declared field types, which are configuration. Handing over the answer keeps that knowledge
/// in one place, and a lint asking "what references this" cannot get a different answer from
/// `refsto` in a document.
pub fn build_view(reg: &TextView, namespaces: &Kinds) -> mockspace_lint_rules::RegistryView {
    let rows: BTreeMap<String, mockspace_lint_rules::RowFields> = reg
        .iter()
        .map(|(q, row)| (q.to_string(), row.fields.clone()))
        .collect();
    mockspace_lint_rules::RegistryView::new(rows, reverse_edges(reg, namespaces))
}

/// The finding kinds the engine emits beside the registry crate's (`FINDING_KINDS`): what only a
/// rendered document can show, and a listing of the templates and documents git could not make,
/// which a tool that renders and reads none never finds.
pub const ENGINE_FINDING_KINDS: &[&str] = &["dangling-reference", "references-not-read"];
mod config_keys;
#[cfg(test)]
pub(crate) mod engine_world;
pub use config_keys::{ROOT_KEYS, config_unknown_keys, root_unknown_keys};
#[cfg(test)]
mod parity_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// A kind as these tests declare it, written out as the text of a declaration layer.
    #[derive(Clone)]
    struct RegistryNamespace {
        key:         String,
        title:       Option<String>,
        description: Option<String>,
        value_field: Option<String>,
        group_by:    Option<String>,
        fields:      Vec<RegistryField>,
    }

    /// A field as these tests declare it.
    #[derive(Clone)]
    struct RegistryField {
        name:        String,
        r#type:      String,
        required:    bool,
        description: Option<String>,
        visibility:  FieldVisibility,
        values:      Vec<String>,
        min:         Option<i64>,
        max:         Option<i64>,
    }

    /// The declarations of `nss`, as one layer's text.
    fn decl_of(nss: &[RegistryNamespace]) -> String {
        let q = |s: &str| format!("{s:?}");
        let mut out = String::new();
        for n in nss {
            out.push_str(&format!("[[registry.namespace]]\nkey = {}\n", q(&n.key)));
            for (k, v) in [
                ("title", &n.title),
                ("description", &n.description),
                ("value_field", &n.value_field),
                ("group_by", &n.group_by),
            ] {
                if let Some(v) = v {
                    out.push_str(&format!("{k} = {}\n", q(v)));
                }
            }
            for f in &n.fields {
                out.push_str(&format!(
                    "[[registry.namespace.field]]\nname = {}\ntype = {}\nrequired = {}\n",
                    q(&f.name),
                    q(&f.r#type),
                    f.required
                ));
                if let Some(d) = &f.description {
                    out.push_str(&format!("description = {}\n", q(d)));
                }
                if f.visibility == FieldVisibility::Internal {
                    out.push_str("visibility = \"internal\"\n");
                }
                if !f.values.is_empty() {
                    let vs: Vec<String> = f.values.iter().map(|v| q(v)).collect();
                    out.push_str(&format!("values = [{}]\n", vs.join(", ")));
                }
                if let Some(m) = f.min {
                    out.push_str(&format!("min = {m}\n"));
                }
                if let Some(m) = f.max {
                    out.push_str(&format!("max = {m}\n"));
                }
            }
        }
        out
    }

    /// The kinds `nss` fold into, held fit.
    fn kinds(nss: &[RegistryNamespace]) -> Kinds {
        let text = decl_of(nss);
        let (kinds, refused) = Kinds::from_layers(&[Layer {
            label: "t",
            text:  &text,
        }]);
        assert!(
            refused.is_empty(),
            "control: the declarations are fit: {refused:?}"
        );
        kinds
    }

    /// `cfg` with `nss` as its declarations.
    fn with_kinds(cfg: &mut crate::config::Config, nss: &[RegistryNamespace]) {
        cfg.registry_declarations = ("t".into(), decl_of(nss));
        cfg.registry_kinds = kinds(nss);
    }

    fn ns(key: &str, value_field: Option<&str>) -> RegistryNamespace {
        RegistryNamespace {
            key:         key.into(),
            title:       None,
            description: None,
            value_field: value_field.map(|s| s.to_string()),
            group_by:    None,
            fields:      vec![],
        }
    }

    /// What the checks of the folded kinds refuse of `nss`, read as one layer, with the kinds that
    /// collide with `roots`, as the findings they report as.
    fn collisions(
        nss: &[RegistryNamespace],
        roots: &BTreeMap<String, String>,
    ) -> Vec<RegistryFinding> {
        let text = decl_of(nss);
        let (kinds, mut refused) = Kinds::from_layers(&[Layer {
            label: "t",
            text:  &text,
        }]);
        refused.extend(kinds.root_collisions(roots.keys().map(String::as_str)));
        refused
            .iter()
            .map(|r| {
                RegistryFinding {
                    kind:    r.kind(),
                    message: r.to_string(),
                    source:  None,
                    line:    None,
                }
            })
            .collect()
    }

    /// `law` with the one field these tests' rows write.
    fn law_with_statement() -> RegistryNamespace {
        let mut law = ns("law", None);
        law.fields = vec![RegistryField {
            name:        "statement".into(),
            r#type:      "string".into(),
            required:    false,
            description: None,
            visibility:  FieldVisibility::Public,
            values:      Vec::new(),
            min:         None,
            max:         None,
        }];
        law
    }

    /// The registry of `text`, one table file, gathered against `nss` and closed, every row held fit.
    fn closed_of(nss: &[RegistryNamespace], text: &str) -> Registry<Closed> {
        let mut reg = Registry::new(kinds(nss));
        reg.gather(&Origin::Own, &Table, "t.toml", text.as_bytes());
        let reg = reg.close();
        assert!(
            reg.refusals().is_empty(),
            "control: every row is fit: {:?}",
            reg.refusals()
        );
        reg
    }

    /// The registry `reg`'s rows stand for, read against `nss` with each field a row writes and
    /// `nss` does not declare declared as a string, and `cfg` with those declarations.
    fn standing(
        nss: &[RegistryNamespace],
        reg: &TextView,
        cfg: &mut crate::config::Config,
    ) -> Registry<Closed> {
        let mut nss = nss.to_vec();
        for row in reg.rows() {
            if !nss.iter().any(|n| n.key == row.kind) {
                nss.push(ns(&row.kind, None));
            }
            let n = nss.iter_mut().find(|n| n.key == row.kind).unwrap();
            let missing: Vec<&String> = row
                .fields
                .keys()
                .filter(|f| !n.fields.iter().any(|d| d.name == **f))
                .collect();
            for name in missing {
                n.fields.push(RegistryField {
                    name:        name.clone(),
                    r#type:      "string".into(),
                    required:    false,
                    description: None,
                    visibility:  FieldVisibility::Public,
                    values:      Vec::new(),
                    min:         None,
                    max:         None,
                });
            }
        }
        with_kinds(cfg, &nss);
        // A field a shipped kind requires and the row leaves out is written as the row's key.
        let mut filled = reg.clone();
        for row in reg.rows() {
            let mut row = row.clone();
            for f in cfg
                .registry_kinds
                .get(&row.kind)
                .into_iter()
                .flat_map(|k| k.fields.iter())
            {
                if f.required && !row.fields.contains_key(&f.name) {
                    row.fields.insert(f.name.clone(), row.key.clone());
                }
            }
            filled.insert(row);
        }
        let closed = mockspace_registry::test_world::closed_of_view(&filled, &cfg.registry_kinds);
        assert!(
            closed.refusals().is_empty(),
            "control: {:?}",
            closed.refusals()
        );
        closed
    }

    /// `text` rendered against the pages of `reg`'s rows, read against `nss`, in `cfg`.
    fn r_in(
        text: &str,
        nss: &[RegistryNamespace],
        reg: &TextView,
        cfg: &mut crate::config::Config,
    ) -> String {
        let closed = standing(nss, reg, cfg);
        let roots = cfg.registry_roots.clone();
        let (pages, _) = resolve_data(
            &closed,
            &roots,
            Path::new("/r"),
            Path::new("/r/docs"),
            &*cfg,
        );
        resolve_all(
            text,
            &pages,
            &roots,
            Path::new("/r"),
            Path::new("/r/docs"),
            &*cfg,
        )
    }

    fn r_all(text: &str, nss: &[RegistryNamespace], reg: &TextView) -> String {
        r_in(
            text,
            nss,
            reg,
            &mut crate::config::Config::from_dir(Path::new("/nonexistent")),
        )
    }

    fn reg_with(slug: &str, namespace: &str, fields: &[(&str, &str)]) -> TextView {
        let mut reg = TextView::default();
        let row = TextRow {
            key:    slug.into(),
            kind:   namespace.into(),
            source: PathBuf::from("t.toml"),
            line:   1,
            fields: fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        };
        reg.insert(row);
        reg
    }

    #[test]
    fn a_row_reference_is_its_slug() {
        let reg = reg_with("xpbd", "vocab", &[]);
        let out = r_all("see {{ reg::vocab::xpbd }} now", &[ns("vocab", None)], &reg);
        assert_eq!(out, "see xpbd now");
    }

    #[test]
    fn a_field_reference_renders_that_field() {
        // Lets a document state a constant once and have every mention of it
        // stay current.
        let reg = reg_with("froxel", "constant", &[("value", "32 km")]);
        let out = r_all(
            "reaches {{ reg::constant::froxel::value }} out",
            &[ns("constant", None)],
            &reg,
        );
        assert_eq!(out, "reaches 32 km out");
    }

    #[test]
    fn an_unknown_row_or_field_is_left_alone() {
        let reg = reg_with("xpbd", "vocab", &[("what", "w")]);
        let text = "{{ reg::vocab::nope }} and {{ reg::vocab::xpbd::missing }}";
        assert_eq!(r_all(text, &[ns("vocab", None)], &reg), text);
    }

    #[test]
    fn code_fences_are_not_rewritten() {
        let reg = reg_with("xpbd", "vocab", &[]);
        let text = "a {{ reg::vocab::xpbd }}\n```\nb {{ reg::vocab::xpbd }}\n```";
        let out = r_all(text, &[ns("vocab", None)], &reg);
        assert!(
            out.contains("```\nb {{ reg::vocab::xpbd }}\n```"),
            "fence rewritten: {out}"
        );
    }

    #[test]
    fn a_placeholder_is_required_for_a_reference() {
        // The braces are what make a reference stated rather than guessed. A
        // project with a root named `core` would otherwise silently link
        // `core::mem::12`, and prose about code would be rewritten by accident.
        let exprs = placeholder_exprs("a {{ reg::vocab::xpbd }} and bare reg::vocab::xpbd");
        assert_eq!(exprs.len(), 1);
        assert_eq!(exprs[0].1, "reg::vocab::xpbd");
    }

    #[test]
    fn one_syntax_covers_rows_fields_tables_and_files() {
        let reg = reg_with("xpbd", "vocab", &[("what", "constraint projection")]);
        let nss = vec![ns("vocab", None)];
        let r = |s: &str| {
            let cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
            r_in(s, &nss, &reg, &mut cfg.clone())
        };
        assert_eq!(r("{{ reg::vocab::xpbd }}"), "xpbd");
        assert_eq!(r("{{ reg::vocab::xpbd::what }}"), "constraint projection");
        // The id cell carries the row's anchor inline, so a reference lands on
        // the row itself rather than on a restatement of it below the table.
        assert!(r("{{ reg::vocab }}").contains("<a id=\"xpbd\"></a>xpbd"));
        // Unresolvable stays visibly unresolved rather than becoming a
        // plausible-looking wrong link.
        assert_eq!(r("{{ reg::vocab::nope }}"), "{{ reg::vocab::nope }}");
    }

    #[test]
    fn a_builtin_namespace_is_addressed_directly() {
        // vocab::xpbd, not reg::vocab::xpbd. Builtins exist in every project so
        // the short form is safe everywhere; a project's own namespace stays
        // behind reg:: to read as what it is.
        let reg = reg_with("xpbd", "vocab", &[("what", "constraint projection")]);
        let nss: Vec<RegistryNamespace> = Vec::new();
        assert_eq!(
            r_all("{{ vocab::xpbd::what }}", &nss, &reg),
            "constraint projection"
        );
    }

    #[test]
    fn reference_is_builtin_and_renders_as_a_citation() {
        let mut reg = TextView::default();
        let row = TextRow {
            key:    "burns_hunt".into(),
            kind:   "reference".into(),
            source: PathBuf::from("t.toml"),
            line:   1,
            fields: [
                ("title", "The Visibility Buffer"),
                ("authors", "Burns and Hunt"),
                ("venue", "JCGT"),
                ("year", "2013"),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        };
        reg.insert(row);
        // Short by default: it has to fit a table cell beside hundreds of
        // others, and the full form is one reference away.
        assert_eq!(
            r_all(
                "{{ reference::burns_hunt }}",
                &Vec::<RegistryNamespace>::new(),
                &reg
            ),
            "Burns and Hunt 2013"
        );
        // The full form on request, for prose that wants the title.
        assert_eq!(
            r_all(
                "{{ reference::burns_hunt::citation }}",
                &Vec::<RegistryNamespace>::new(),
                &reg
            ),
            "Burns and Hunt, The Visibility Buffer (JCGT 2013)"
        );
        // A real field is still a real field.
        assert_eq!(
            r_all(
                "{{ reference::burns_hunt::year }}",
                &Vec::<RegistryNamespace>::new(),
                &reg
            ),
            "2013"
        );
    }

    fn field(name: &str, vis: FieldVisibility) -> RegistryField {
        RegistryField {
            name:        name.into(),
            r#type:      "string".into(),
            required:    false,
            description: None,
            visibility:  vis,
            values:      Vec::new(),
            min:         None,
            max:         None,
        }
    }

    /// A field holds references because its declared TYPE says so, never
    /// because it is called `provenance`.
    ///
    /// Reference validation used to read one hardcoded field name. That works
    /// for a project whose every reference-bearing field happens to carry that
    /// name, and silently ignores the rest, which the registry design warns
    /// against in its own words: provenance is deliberately not universal
    /// because baking one consumer's field into the mechanism warps the feature
    /// around it.
    ///
    /// The control below is the same field, same bad citation, declared as an
    /// ordinary `string[]`. It must produce nothing. Without it this test is
    /// equally consistent with a validator that reports every field.
    #[test]
    fn a_field_typed_as_a_reference_is_validated_whatever_it_is_called() {
        let mut ns = ns("law", None);
        ns.fields = vec![RegistryField {
            name:        "rests_on".into(),
            r#type:      "ref[]".into(),
            required:    false,
            description: None,
            visibility:  FieldVisibility::Public,
            values:      Vec::new(),
            min:         None,
            max:         None,
        }];
        let reg = reg_with("seam", "law", &[("rests_on", "nosuchroot::design::1")]);
        let found = validate::validate_provenance(
            Path::new("."),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &reg,
            &kinds(std::slice::from_ref(&ns)),
        );
        assert!(
            found.iter().any(|f| f.kind == "unknown-provenance-root"),
            "a `ref[]` field named something other than `provenance` went unvalidated: {found:?}"
        );
    }

    /// The scalar form of the reference type, which nothing else exercises.
    ///
    /// `is_reference_type` matches `ref` and `ref[]`, and both new tests used the
    /// array. Deleting the `"ref" |` arm broke nothing, which is the definition
    /// of an unpinned declaration. Verified by hand on a real fixture first;
    /// committed so the next person does not have to.
    #[test]
    fn a_scalar_ref_field_is_validated_like_the_array_form() {
        let mut ns = ns("law", None);
        ns.fields = vec![RegistryField {
            name:        "derives_from".into(),
            r#type:      "ref".into(),
            required:    false,
            description: None,
            visibility:  FieldVisibility::Public,
            values:      Vec::new(),
            min:         None,
            max:         None,
        }];
        let reg = reg_with("seam", "law", &[("derives_from", "nosuchroot::design::1")]);
        let found = validate::validate_provenance(
            Path::new("."),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &reg,
            &kinds(std::slice::from_ref(&ns)),
        );
        assert!(
            found.iter().any(|f| f.kind == "unknown-provenance-root"),
            "a scalar `ref` field went unvalidated: {found:?}"
        );
    }

    /// The message names where a root is actually declared, `[ref.roots.*]`,
    /// never `[registry.roots]`. Roots live under `[ref]`
    /// (`RawConfig::ref_cfg`, `#[serde(rename = "ref")]`); `[[registry.namespace]]`
    /// is namespaces, and nothing in the config ever reads a `roots` key there.
    /// A reader following the old message wrote exactly that and stayed silent
    /// on both sides: serde discarded the misplaced table and this check still
    /// reported the root unknown.
    #[test]
    fn the_unknown_root_message_names_the_real_table() {
        let mut ns = ns("law", None);
        ns.fields = vec![RegistryField {
            name:        "provenance".into(),
            r#type:      "ref".into(),
            required:    false,
            description: None,
            visibility:  FieldVisibility::Public,
            values:      Vec::new(),
            min:         None,
            max:         None,
        }];
        let reg = reg_with("seam", "law", &[("provenance", "nosuchroot::design::1")]);
        let found = validate::validate_provenance(
            Path::new("."),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &reg,
            &kinds(std::slice::from_ref(&ns)),
        );
        let msg = &found
            .iter()
            .find(|f| f.kind == "unknown-provenance-root")
            .expect("a reference to an undeclared root is reported")
            .message;
        assert!(
            msg.contains("[ref.roots"),
            "the message does not name [ref.roots.*], where a root is actually \
             declared: {msg}"
        );
        assert!(
            !msg.contains("[registry.roots]"),
            "the message still points at [registry.roots], which is not where \
             roots are read from: {msg}"
        );
    }

    #[test]
    fn an_ordinary_field_holding_the_same_text_is_not_validated() {
        let mut ns = ns("law", None);
        ns.fields = vec![RegistryField {
            name:        "rests_on".into(),
            r#type:      "string[]".into(),
            required:    false,
            description: None,
            visibility:  FieldVisibility::Public,
            values:      Vec::new(),
            min:         None,
            max:         None,
        }];
        let reg = reg_with("seam", "law", &[("rests_on", "nosuchroot::design::1")]);
        let found = validate::validate_provenance(
            Path::new("."),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &reg,
            &kinds(std::slice::from_ref(&ns)),
        );
        assert!(
            found.is_empty(),
            "the control: prose that merely looks like a citation, in a field \
             nobody declared as holding references, must not be reported: {found:?}"
        );
    }

    #[test]
    fn an_internal_field_never_becomes_a_column() {
        // The field stays validated and greppable in the source; what it does
        // not do is reach a reader who cannot act on it.
        let mut ns = ns("law", None);
        ns.fields = vec![
            field("what", FieldVisibility::Public),
            field("seed_id", FieldVisibility::Internal),
        ];
        let reg = reg_with("keys", "law", &[
            ("what", "a key is closed"),
            ("seed_id", "[24B]"),
        ]);
        let cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        let table = render_table(
            &kinds(std::slice::from_ref(&ns)),
            kinds(std::slice::from_ref(&ns)).get(&ns.key).unwrap(),
            &reg,
            &cfg,
        );
        assert!(table.contains("what"), "{table}");
        assert!(
            !table.contains("seed_id"),
            "internal column rendered: {table}"
        );
        assert!(!table.contains("[24B]"), "internal value rendered: {table}");
    }

    #[test]
    fn an_internal_field_does_not_resolve_by_reference() {
        // Otherwise the guarantee has a documented way around it, which is
        // the same as not having it. The reference is reported where it is
        // written, so the page carries neither the value nor the braces.
        let mut ns = ns("law", None);
        ns.fields = vec![field("seed_id", FieldVisibility::Internal)];
        let reg = reg_with("keys", "law", &[("seed_id", "[24B]")]);
        let text = "{{ reg::law::keys::seed_id }}";
        let page = r_all(text, &[ns], &reg);
        assert!(
            !page.contains("[24B]"),
            "the value reached the page: {page}"
        );
        assert!(!page.contains("{{"), "the braces reached the page: {page}");
    }

    #[test]
    fn a_citation_into_an_internal_root_leaves_no_trace_in_prose() {
        // The reference stays in the source, where it is checked and is the
        // provenance record. It does not reach a reader who cannot open what it
        // names, and it does not leave the punctuation that framed it behind.
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.internal_roots = ["seed".to_string()].into_iter().collect();
        cfg.registry_roots = [("seed".to_string(), "corpus".to_string())]
            .into_iter()
            .collect();
        let reg = Pages::empty();
        let r = |s: &str| r_in(s, &[], &reg, &mut cfg.clone());
        assert_eq!(
            r("The split becomes structural ({{ seed::design::189 }})."),
            "The split becomes structural."
        );
        assert_eq!(
            r("Bounded ({{ seed::design::618 }} {{ seed::identity::61 }})."),
            "Bounded."
        );
    }

    #[test]
    fn an_internal_root_is_filtered_per_item_not_per_cell() {
        // A row sourced from both an internal corpus and a public document
        // keeps the citation a reader can follow. Dropping the whole cell
        // would lose the useful one in order to hide the useless one.
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.internal_roots = ["seed".to_string()].into_iter().collect();
        let mut ns = ns("law", None);
        ns.fields = vec![field("provenance", FieldVisibility::Public)];
        let reg = reg_with("keys", "law", &[(
            "provenance",
            "seed::design::844, mock::design::12",
        )]);
        let table = render_table(
            &kinds(std::slice::from_ref(&ns)),
            kinds(std::slice::from_ref(&ns)).get(&ns.key).unwrap(),
            &reg,
            &cfg,
        );
        assert!(
            !table.contains("seed::design"),
            "internal root survived: {table}"
        );
        assert!(
            table.contains("mock::design::12"),
            "public citation lost: {table}"
        );
    }

    #[test]
    fn a_column_emptied_by_filtering_drops_like_any_empty_column() {
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.internal_roots = ["seed".to_string()].into_iter().collect();
        let mut ns = ns("law", None);
        ns.fields = vec![field("provenance", FieldVisibility::Public)];
        let reg = reg_with("keys", "law", &[("provenance", "seed::design::844")]);
        let table = render_table(
            &kinds(std::slice::from_ref(&ns)),
            kinds(std::slice::from_ref(&ns)).get(&ns.key).unwrap(),
            &reg,
            &cfg,
        );
        assert!(!table.contains("provenance"), "empty column kept: {table}");
    }

    #[test]
    fn prose_is_not_mistaken_for_a_citation_and_eaten() {
        // A field holding ordinary text that happens to contain `::` must
        // survive filtering intact.
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.internal_roots = ["seed".to_string()].into_iter().collect();
        let mut ns = ns("law", None);
        ns.fields = vec![field("what", FieldVisibility::Public)];
        let reg = reg_with("keys", "law", &[(
            "what",
            "std::mem::swap is not a citation",
        )]);
        let table = render_table(
            &kinds(std::slice::from_ref(&ns)),
            kinds(std::slice::from_ref(&ns)).get(&ns.key).unwrap(),
            &reg,
            &cfg,
        );
        assert!(
            table.contains("std::mem::swap is not a citation"),
            "{table}"
        );
    }

    #[test]
    fn a_crate_document_resolves_references_like_any_other() {
        // A crate document is where most references naturally live: it is where
        // a crate states which laws bind it and which constants it depends on.
        // Per-crate generation applied placeholders but never resolved
        // references, so every one rendered literally and nothing reported it,
        // which reads as a templating bug rather than as a missing check.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let mock = tmp.path().join("mock");
        let crate_dir = mock.join("crates").join("proj-store");
        std::fs::create_dir_all(&crate_dir).unwrap();
        std::fs::write(
            crate_dir.join("DESIGN.md.tmpl"),
            "# store\n\nBound by {{ reg::law::keys }}.\n",
        )
        .unwrap();
        std::fs::write(
            crate_dir.join("Cargo.toml"),
            "[package]\nname = \"proj-store\"\n",
        )
        .unwrap();
        let docs = tmp.path().join("docs");
        std::fs::create_dir_all(&docs).unwrap();

        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.mock_dir = mock.clone();
        cfg.src_dirs = vec![mock.join("crates")];
        cfg.docs_dir = docs.clone();
        cfg.repo_root = tmp.path().to_path_buf();
        cfg.crate_prefix = "proj".into();
        let reg = reg_with("keys", "law", &[("statement", "a key is closed")]);
        let closed = standing(&[ns("law", None)], &reg, &mut cfg);
        let (reg, _) = resolve_data(&closed, &BTreeMap::new(), &cfg.repo_root, &docs, &cfg);
        let crates = crate::parse::discover_crates_in(&cfg.src_dirs, &cfg.crate_prefix);
        let ph = crate::render_design::Placeholders::compute(&crates, &cfg);
        let plan = crate::document::plan(&cfg, &crates);
        crate::document::render_all(&plan, &ph, &reg, &cfg);

        let out: String = std::fs::read_dir(&docs)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| std::fs::read_to_string(e.path()).unwrap_or_default())
            .collect();
        assert!(!out.is_empty(), "no per-crate document was generated");
        assert!(
            !out.contains("{{ reg::law::keys }}"),
            "the reference rendered literally: {out}"
        );
        assert!(
            out.contains("Bound by keys."),
            "the row did not render as its slug: {out}"
        );
    }

    #[test]
    fn an_unresolved_token_in_a_generated_document_is_reported() {
        // The net that catches a generation path forgetting to resolve. Two
        // did, and the symptom was a literal reference in a finished document
        // with nothing saying so.
        let doc =
            "# T\n\nBound by {{ reg::law::keys }}.\n\n```\nwrite {{ reg::law::x }}\n```\n\nDone.\n";
        let found = unresolved_in_generated(doc);
        assert_eq!(found, vec!["{{ reg::law::keys }}"], "{found:?}");
    }

    #[test]
    fn a_resolved_document_reports_nothing() {
        assert!(unresolved_in_generated("# T\n\nAll [good](LAW.md#keys).\n").is_empty());
    }

    #[test]
    fn a_crate_reference_resolves_before_its_document_is_written() {
        // The docs directory is cleaned at the start of a run and refilled
        // during it. Globbing for the file therefore answered "has this been
        // written yet" rather than "what is this crate's document", so a
        // reference from a crate rendered early to one rendered later resolved
        // to nothing, silently, in the finished document.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let crates_dir = tmp.path().join("mock").join("crates");
        std::fs::create_dir_all(crates_dir.join("proj-plan-validate")).unwrap();
        let docs = tmp.path().join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        // Deliberately empty: the referenced document does not exist yet.

        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.src_dirs = vec![crates_dir];
        cfg.docs_dir = docs.clone();
        cfg.repo_root = tmp.path().to_path_buf();
        cfg.crate_prefix = "proj".into();
        cfg.ordered_docs = true;
        // Built from what will exist, not from what has been written.
        let plan = vec![crate::document::Planned::computed(
            crate::document::DocId::Crate {
                upper:   "PLAN_VALIDATE".into(),
                subject: "OVERVIEW".into(),
                depth:   4,
            },
            String::new(),
        )];
        cfg.doc_index = crate::document::DocIndex::build(&plan, &cfg);

        let reg = Pages::empty();
        let out = resolve_all(
            "see {{ crates::plan_validate }} now",
            &reg,
            &BTreeMap::new(),
            tmp.path(),
            &docs,
            &cfg,
        );
        assert_eq!(
            out, "see [plan-validate](140_PLAN_VALIDATE.md) now",
            "{out}"
        );
    }

    #[test]
    fn a_hyphenated_crate_short_name_resolves() {
        // `crates::plan_validate` is the common shape: most crate names in a
        // prefixed family have a hyphen in the part after the prefix.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let crates_dir = tmp.path().join("mock").join("crates");
        std::fs::create_dir_all(crates_dir.join("proj-plan-validate")).unwrap();
        let docs = tmp.path().join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::write(docs.join("140_PLAN_VALIDATE.md"), "x").unwrap();

        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.src_dirs = vec![crates_dir];
        cfg.docs_dir = docs.clone();
        cfg.repo_root = tmp.path().to_path_buf();
        cfg.crate_prefix = "proj".into();

        let reg = Pages::empty();
        let out = resolve_all(
            "see {{ crates::plan_validate }} now",
            &reg,
            &BTreeMap::new(),
            tmp.path(),
            &docs,
            &cfg,
        );
        assert_eq!(
            out, "see [plan-validate](140_PLAN_VALIDATE.md) now",
            "{out}"
        );
    }

    #[test]
    fn row_data_resolves_against_the_same_index_documents_do() {
        // The wiring, not the unit. Every other test builds the index by hand,
        // so none of them notices when the index is built after the data has
        // already resolved against an empty one. That ordering shipped once and
        // is exactly the bug the index exists to prevent: the fallbacks name
        // `PLAN_VALIDATE.md` where the file is written as `140_PLAN_VALIDATE.md`.
        //
        // The reference is to a crate, because the registry writes no page for a row to
        // link to, and a crate document is what
        // the index still names.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let crates_dir = tmp.path().join("mock").join("crates");
        std::fs::create_dir_all(crates_dir.join("proj-plan-validate")).unwrap();
        let docs = tmp.path().join("docs");
        std::fs::create_dir_all(&docs).unwrap();

        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.ordered_docs = true;
        cfg.src_dirs = vec![crates_dir];
        cfg.docs_dir = docs.clone();
        cfg.repo_root = tmp.path().to_path_buf();
        cfg.crate_prefix = "proj".into();
        let nss = vec![law_with_statement()];
        with_kinds(&mut cfg, &nss.clone());

        let plan = vec![crate::document::Planned::computed(
            crate::document::DocId::Crate {
                upper:   "PLAN_VALIDATE".into(),
                subject: "OVERVIEW".into(),
                depth:   4,
            },
            String::new(),
        )];
        cfg.doc_index = crate::document::DocIndex::build(&plan, &cfg);

        // A row whose field references a crate document, which is what resolve_data
        // settles before any document reads it.
        let reg = closed_of(
            &nss,
            "[[law]]\nid = \"keys\"\nstatement = \"closed\"\n[[law]]\nid = \"derived\"\nstatement = \"see {{ crates::plan_validate }}\"\n",
        );

        let (resolved, findings) = resolve_data(&reg, &BTreeMap::new(), tmp.path(), &docs, &cfg);
        assert!(findings.is_empty(), "{findings:?}");
        let got = resolved
            .get("law::derived")
            .and_then(|r| r.fields.get("statement"))
            .unwrap();
        assert!(
            got.contains("140_PLAN_VALIDATE.md"),
            "row data resolved against an empty index: {got}"
        );
    }

    /// Resolving the data of a registry costs in proportion to the rows and what each cites,
    /// not to the rows times the registry. Each row here cites one shared row, so a per-row
    /// view of the whole registry (its namespace index cloned for every row) is what makes
    /// this slow: at fifteen thousand rows that is two hundred million small allocations,
    /// where the work done is a few thousand lookups. The cost was a profile of one real registry,
    /// an ad-hoc spike outside the bench harness: seconds a run, nothing committed that shows it.
    #[test]
    fn resolving_row_data_does_not_scale_with_rows_times_registry() {
        const ROWS: usize = 15_000;
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        let nss = vec![law_with_statement()];
        with_kinds(&mut cfg, &nss.clone());

        let mut text = String::from("[[law]]\nid = \"base\"\nstatement = \"closed\"\n");
        for i in 0 .. ROWS {
            text.push_str(&format!(
                "[[law]]\nid = \"row{i}\"\nstatement = \"{{{{ law::base::statement }}}}\"\n"
            ));
        }
        let reg = closed_of(&nss, &text);

        let started = std::time::Instant::now();
        let (resolved, findings) = resolve_data(
            &reg,
            &BTreeMap::new(),
            Path::new("/r"),
            Path::new("/r/docs"),
            &cfg,
        );
        let took = started.elapsed();

        assert!(findings.is_empty(), "{findings:?}");
        for i in [0, ROWS / 2, ROWS - 1] {
            let got = resolved
                .get(&format!("law::row{i}"))
                .and_then(|r| r.fields.get("statement"))
                .unwrap();
            assert_eq!(got, "closed", "row{i} did not resolve to the row it cites");
        }
        assert!(
            took < std::time::Duration::from_secs(15),
            "resolving {ROWS} rows took {took:?}: the cost grows with rows times registry"
        );
    }

    #[test]
    fn a_namespace_resolves_without_the_reg_prefix() {
        // `reg::` carried no information: slot zero is either a declared root
        // or a declared namespace. It cost four characters on every reference
        // and read as ceremony.
        let reg = reg_with("keys", "law", &[("statement", "a key is closed")]);
        let nss = vec![ns("law", None)];
        assert_eq!(
            r_all("{{ law::keys::statement }}", &nss, &reg),
            "a key is closed"
        );
    }

    #[test]
    fn pathof_a_row_is_the_file_that_declares_it() {
        // The question a rule telling an agent where to edit is asking.
        let mut reg = TextView::default();
        let row = TextRow {
            key:    "keys".into(),
            kind:   "law".into(),
            source: PathBuf::from("/r/mock/registry/law/seam.toml"),
            line:   1,
            fields: BTreeMap::new(),
        };
        reg.insert(row);

        let cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        let nss = vec![ns("law", None)];
        let out = r_in("{{ pathof(law::keys) }}", &nss, &reg, &mut cfg.clone());
        assert_eq!(out, "mock/registry/law/seam.toml");
    }

    #[test]
    fn a_method_chain_narrows_what_an_expression_resolved_to() {
        let mut reg = TextView::default();
        let row = TextRow {
            key:    "keys".into(),
            kind:   "law".into(),
            source: PathBuf::from("/r/mock/registry/law/seam.toml"),
            line:   1,
            fields: BTreeMap::new(),
        };
        reg.insert(row);
        let cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        let nss = vec![ns("law", None)];
        let r = |e: &str| r_in(e, &nss, &reg, &mut cfg.clone());
        assert_eq!(r("{{ pathof(law::keys).dir() }}"), "mock/registry/law");
        assert_eq!(r("{{ pathof(law::keys).filename() }}"), "seam.toml");
        assert_eq!(r("{{ pathof(law::keys).stem() }}"), "seam");
        assert_eq!(r("{{ pathof(law::keys).ext() }}"), "toml");
        // Chained, applied left to right.
        assert_eq!(r("{{ pathof(law::keys).dir().filename() }}"), "law");
    }

    #[test]
    fn a_list_method_reads_a_multi_valued_result() {
        let reg = reg_with("keys", "law", &[("crates", "store, world, bake")]);
        let nss = vec![ns("law", None)];
        assert_eq!(
            r_all("{{ law::keys::crates.first() }}", &nss, &reg),
            "store"
        );
        assert_eq!(r_all("{{ law::keys::crates.last() }}", &nss, &reg), "bake");
        assert_eq!(r_all("{{ law::keys::crates.count() }}", &nss, &reg), "3");
    }

    #[test]
    fn an_unknown_method_is_reported_rather_than_ignored() {
        // A silently ignored method reads as working. The whole contract is
        // that a reference pointing nowhere is reported.
        let reg = reg_with("keys", "law", &[("crates", "store")]);
        let nss = vec![ns("law", None)];
        let text = "{{ law::keys::crates.nope() }}";
        assert_eq!(r_all(text, &nss, &reg), text);
    }

    #[test]
    fn a_dot_that_is_not_a_method_is_left_alone() {
        // `seed::design::12` has no chain; neither does a field holding a
        // filename. Only a dot followed by a call starts one.
        let reg = reg_with("keys", "law", &[("file", "seam.toml")]);
        let nss = vec![ns("law", None)];
        assert_eq!(r_all("{{ law::keys::file }}", &nss, &reg), "seam.toml");
    }

    #[test]
    fn sourcesof_a_row_is_what_it_rests_on() {
        // A different question from where it is declared, so a different
        // function. Conflating them makes one of the two unaskable.
        let reg = reg_with("keys", "law", &[("provenance", "seed::design::12")]);
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.internal_roots = ["seed".to_string()].into_iter().collect();
        cfg.registry_roots = [("seed".to_string(), "corpus".to_string())]
            .into_iter()
            .collect();
        let nss = vec![ns("law", None)];
        let out = r_in(
            "rests on {{ sourcesof(law::keys) }}.",
            &nss,
            &reg,
            &mut cfg.clone(),
        );
        // The source is an internal root, so it drops and the line tidies.
        assert_eq!(out, "rests on.");
    }

    #[test]
    fn pathof_an_internal_citation_renders_nothing() {
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        cfg.internal_roots = ["seed".to_string()].into_iter().collect();
        cfg.registry_roots = [("seed".to_string(), "corpus".to_string())]
            .into_iter()
            .collect();
        let reg = Pages::empty();
        let out = r_in(
            "from {{ pathof(seed::design::844) }}.",
            &[],
            &reg,
            &mut cfg.clone(),
        );
        assert_eq!(out, "from.", "internal path leaked: {out}");
    }

    #[test]
    fn a_namespace_alone_renders_its_table() {
        let reg = reg_with("xpbd", "vocab", &[]);
        let out = r_all("{{ vocab }}", &[ns("vocab", None)], &reg);
        assert!(out.contains("xpbd"), "{out}");
        assert!(out.contains('|'), "not a table: {out}");
    }

    #[test]
    fn an_unknown_single_word_is_left_alone() {
        // Otherwise a stray word in prose would be eaten as a namespace.
        let reg = reg_with("xpbd", "vocab", &[]);
        assert_eq!(
            r_all("{{ nope }}", &[ns("vocab", None)], &reg),
            "{{ nope }}"
        );
    }

    #[test]
    fn the_reg_prefix_still_resolves() {
        // Thousands of references were written with it.
        let reg = reg_with("keys", "law", &[("statement", "a key is closed")]);
        let nss = vec![ns("law", None)];
        assert_eq!(
            r_all("{{ reg::law::keys::statement }}", &nss, &reg),
            "a key is closed"
        );
    }

    #[test]
    fn a_namespace_that_is_also_a_root_is_reported() {
        // Otherwise `law::x` is ambiguous and the answer is a precedence rule
        // nobody can remember.
        let roots = [("law".to_string(), "docs/law".to_string())]
            .into_iter()
            .collect();
        let found = collisions(&[ns("law", None)], &roots);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].message.contains("ambiguous"), "{found:?}");
    }

    #[test]
    fn one_key_declared_twice_is_reported() {
        // A key is global over the registry directory, so a second declaration
        // does not partition anything: it gives one name two schemas, and the
        // rows of one are read against the other with nothing saying so.
        let roots = std::collections::BTreeMap::new();
        let found = collisions(&[ns("query", None), ns("query", None)], &roots);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].kind, "duplicate-namespace-key", "{found:?}");
        assert!(found[0].message.contains('`'), "{found:?}");
        assert!(found[0].message.contains("query"), "{found:?}");
    }

    #[test]
    fn a_roster_of_distinct_keys_is_silent() {
        // The control on the arm above. Without it the report there is also
        // what a check that fires on every roster would produce, and the two
        // are indistinguishable from one assertion.
        let roots = std::collections::BTreeMap::new();
        let found = collisions(
            &[ns("query", None), ns("capture", None), ns("ruling", None)],
            &roots,
        );
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_key_declared_three_times_is_reported_twice() {
        // Once per shadowing declaration rather than once per name, so the
        // count says how many schemas are in play. A single finding for a
        // triple would read as one stray duplicate.
        let roots = std::collections::BTreeMap::new();
        let found = collisions(&[ns("q", None), ns("q", None), ns("q", None)], &roots);
        assert_eq!(found.len(), 2, "{found:?}");
    }

    #[test]
    fn a_duplicate_and_a_root_collision_are_both_reported() {
        // Two independent defects on one roster, so neither check swallows the
        // other's finding: the duplicate pass runs over every declaration
        // before the collision pass starts.
        let roots = [("law".to_string(), "docs/law".to_string())]
            .into_iter()
            .collect();
        let found = collisions(&[ns("law", None), ns("law", None)], &roots);
        let kinds: Vec<&str> = found.iter().map(|f| f.kind).collect();
        assert!(kinds.contains(&"duplicate-namespace-key"), "{found:?}");
        assert!(kinds.contains(&"namespace-root-collision"), "{found:?}");
    }

    /// Every kind the function can produce is in `FINDING_KINDS`.
    ///
    /// Two of its three were absent from that list with nothing reporting it,
    /// which the list's own comment recorded and nothing checked. This is the
    /// check, and it is over what the function actually emits rather than over
    /// a second list somebody maintains.
    #[test]
    fn every_kind_this_function_emits_is_registered() {
        let roots = [("law".to_string(), "docs/law".to_string())]
            .into_iter()
            .collect();
        let found = collisions(&[ns("law", None), ns("law", None), ns("reg", None)], &roots);
        let kinds: std::collections::BTreeSet<&str> = found.iter().map(|f| f.kind).collect();
        assert_eq!(
            kinds.len(),
            3,
            "the roster did not produce all three: {found:?}"
        );
        for kind in kinds {
            assert!(
                super::validate::FINDING_KINDS.contains(&kind),
                "`{kind}` is emitted and is not in FINDING_KINDS"
            );
        }
    }

    fn three_laws() -> (TextView, Vec<RegistryNamespace>) {
        let mut reg = TextView::default();
        let mut n = ns("law", None);
        n.fields = vec![
            RegistryField {
                name:        "name".into(),
                r#type:      "string".into(),
                required:    false,
                description: None,
                visibility:  FieldVisibility::Public,
                values:      Vec::new(),
                min:         None,
                max:         None,
            },
            RegistryField {
                name:        "crates".into(),
                r#type:      "string[]".into(),
                required:    false,
                description: None,
                visibility:  FieldVisibility::Public,
                values:      Vec::new(),
                min:         None,
                max:         None,
            },
        ];
        for (slug, name, crates) in [
            ("keys", "the key law", "store, bake"),
            ("seam", "the seam", "seam"),
            ("rank", "the rank law", "store"),
        ] {
            let row = TextRow {
                key:    slug.into(),
                kind:   "law".into(),
                source: PathBuf::from("t.toml"),
                line:   1,
                fields: [
                    ("name".to_string(), name.to_string()),
                    ("crates".to_string(), crates.to_string()),
                ]
                .into_iter()
                .collect(),
            };
            reg.insert(row);
        }
        (reg, vec![n])
    }

    /// What `expr` finds against the pages of `three_laws`.
    fn found_of(expr: &str) -> Option<Found> {
        let (reg, nss) = three_laws();
        let mut cfg = crate::config::Config::from_dir(Path::new("/nonexistent"));
        let closed = standing(&nss, &reg, &mut cfg);
        let (pages, _) = resolve_data(
            &closed,
            &BTreeMap::new(),
            Path::new("/r"),
            Path::new("/r/docs"),
            &cfg,
        );
        pages.found(
            expr,
            &BTreeMap::new(),
            Path::new("/r"),
            Path::new("/r/docs"),
            &cfg,
        )
    }

    fn q(expr: &str) -> Found {
        found_of(expr).expect("did not resolve")
    }

    #[test]
    fn where_filters_a_table_by_substring_or_exactly() {
        // Both questions are common: which rows name exactly this crate, and
        // which rows mention it at all.
        let Found::Table {
            rows,
            ..
        } = q("law.where(crates~store)")
        else {
            panic!()
        };
        assert_eq!(rows.len(), 2, "{rows:?}");
        let Found::Table {
            rows,
            ..
        } = q("law.where(crates=store)")
        else {
            panic!()
        };
        assert_eq!(rows.len(), 1, "exact match matched a substring: {rows:?}");
    }

    #[test]
    fn select_narrows_the_columns_and_count_ends_a_chain() {
        let Found::Table {
            columns,
            ..
        } = q("law.select(id,name)")
        else {
            panic!()
        };
        assert_eq!(columns, vec!["id", "name"]);
        assert_eq!(q("law.where(crates~store).count()"), Found::Count(2));
    }

    #[test]
    fn a_query_renders_one_way_for_a_document_and_another_for_a_terminal() {
        // The identity that makes the subcommand worth having: one lookup, and
        // the shape decides the presentation rather than the caller.
        let table = q("law.select(id,name)");
        assert!(table.to_markdown().contains('|'), "markdown lost its pipes");
        assert!(
            !table.to_terminal().contains('|'),
            "terminal kept markdown pipes"
        );
        assert!(table.to_terminal().contains("3 rows in law"));
    }

    #[test]
    fn a_terminal_shows_link_text_without_its_target() {
        // Row data holds resolved references, so a field can carry a markdown
        // link. At a prompt the target is unclickable and the brackets are
        // noise around the only part worth reading.
        let r = Found::Row {
            namespace: "law".into(),
            slug:      "keys".into(),
            fields:    vec![(
                "crates".into(),
                "[world](120_WORLD.md), [store](130_STORE.md)".into(),
            )],
        };
        let t = r.to_terminal();
        assert!(t.contains("world, store"), "{t}");
        assert!(
            !t.contains("120_WORLD.md"),
            "target survived into the terminal: {t}"
        );
    }

    #[test]
    fn an_unknown_verb_does_not_resolve() {
        assert!(found_of("law.nope(x)").is_none());
        // A column that does not exist is the same kind of nothing.
        assert!(found_of("law.where(nope~x)").is_none());
    }

    #[test]
    fn slugs_are_snake_case() {
        assert!(is_valid_slug("xpbd") && is_valid_slug("waist_a") && is_valid_slug("lane_2"));
        assert!(!is_valid_slug("Waist-A"));
        assert!(!is_valid_slug("2fast"));
        assert!(!is_valid_slug(""));
    }

    #[test]
    fn vocab_and_the_builtin_roots_need_no_declaration() {
        let merged = kinds(&[]);
        assert!(
            merged.get("vocab").is_some(),
            "the shipped kinds come without a declaration"
        );
        let roots = builtin_roots("mock");
        assert_eq!(roots.get("mock").map(String::as_str), Some("mock"));
        assert_eq!(roots.get("live").map(String::as_str), Some("."));
        // Project-specific roots stay the project's: not every project indexes
        // a corpus, so nothing named `seed` is baked in.
        assert!(!roots.contains_key("seed"));
    }
}
