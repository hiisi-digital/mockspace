//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Load a registry belonging to another project, and hold it to the same gates.
//!
//! ## Why this exists
//!
//! Every other registry test runs against fixtures written alongside the code
//! that reads them, so both sides share whatever the author assumed. The only
//! large registry in the workspace was written by a different project, against
//! a different reading of the same design, before most of this code existed:
//! fifteen namespaces and a few thousand rows in `widget`.
//!
//! A parser that agrees with its own fixtures and nothing else is a parser
//! nobody has tested. This is the arm that can disagree.
//!
//! ## Why it is opt-in rather than pinned to a path
//!
//! It reads a tree that is not part of this repository, so it is skipped unless
//! `MOCKSPACE_FOREIGN_REGISTRY` names one. A test that hard-codes a sibling
//! clone's path passes on one machine and fails everywhere else, which is worse
//! than a test that says plainly it did not run.
//!
//! It carries `#[ignore]` rather than a skip-and-return, and it panics rather
//! than returning when the variable is absent: `cargo test` captures stdout and
//! stderr for a test that passes, so a skip notice printed from inside a `#[test]`
//! that then returns `ok` is invisible under a plain `cargo test` and reads
//! exactly like a real pass. A failing test's captured output is always shown,
//! `#[ignore]` keeps it out of a default run, and `--ignored` still reports
//! *why* nothing ran the moment the variable is missing, because the panic
//! message is exactly what a failing test prints.
//!
//! Set it to the project's `mock/` directory:
//!
//! ```text
//! MOCKSPACE_FOREIGN_REGISTRY=<path to a project's mock dir> \
//!     cargo test --test foreign_registry_loads -- --ignored
//! ```
//!
//! Anything this finds that is genuinely a defect gets a minimal fixture
//! committed here, so the finding survives without the sibling clone.

use std::path::PathBuf;

use mockspace::registry::Kinds;

fn foreign_mock_dir() -> PathBuf {
    let raw = std::env::var("MOCKSPACE_FOREIGN_REGISTRY").unwrap_or_else(|_| {
        panic!(
            "set MOCKSPACE_FOREIGN_REGISTRY to another project's mock/ directory \
             to run this. It panics rather than returning, because a silent \
             return reads as a pass and verifies nothing."
        )
    });
    let expanded = if let Some(rest) = raw.strip_prefix("~/") {
        PathBuf::from(std::env::var("HOME").expect("HOME is set")).join(rest)
    } else {
        PathBuf::from(raw)
    };
    if !expanded.is_dir() {
        panic!(
            "MOCKSPACE_FOREIGN_REGISTRY={} is not a directory",
            expanded.display()
        );
    }
    expanded
}

/// The refusals of `cfg`'s registry, gathered and closed, by finding kind.
fn refused_kinds(cfg: &mockspace::config::Config) -> Vec<&'static str> {
    let reg = mockspace::registry::load_registry_for(cfg).expect("the registry reads");
    mockspace::registry::validate(&reg)
        .iter()
        .map(|f| f.kind)
        .collect()
}

#[test]
#[ignore = "set MOCKSPACE_FOREIGN_REGISTRY to a mock/ directory to run this"]
fn a_foreign_registry_is_gathered_and_every_finding_listed() {
    let mock_dir = foreign_mock_dir();
    // `Config::from_dir` looks in the mock dir first and then at the repo root, so a project
    // whose config sits at either is read as its own tools read it.
    let cfg = mockspace::config::Config::from_dir(&mock_dir);
    let kinds = &cfg.registry_kinds;
    let (_, declared) = Kinds::from_layers(&mockspace::registry::RegistryEnv::declarations(&cfg));
    eprintln!(
        "kinds: {}",
        kinds
            .iter()
            .map(|k| k.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert!(
        kinds.iter().count() > 2 || !declared.is_empty(),
        "the foreign project declares no kind of its own, so this run proves nothing. Point the \
         variable at a project that declares some."
    );
    for r in &declared {
        eprintln!("declaration [{}] {r}", r.kind());
    }

    let reg = mockspace::registry::load_registry_for(&cfg).expect("the registry reads");
    let rows = reg.rows().count();
    let refusals = reg.refusals();
    eprintln!("rows typed: {rows}");
    eprintln!("ids withheld: {}", reg.withheld().count());
    let mut by_kind: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for r in refusals {
        *by_kind.entry(r.kind()).or_default() += 1;
    }
    for (kind, n) in &by_kind {
        eprintln!("refused [{kind}]: {n}");
    }
    for r in refusals {
        eprintln!("  [{}] {r}", r.kind());
    }
    // Every file is read as rows or refused by name, never passed over in silence: the drop the
    // loader before the gather made without a word.
    let stores = mockspace::registry::RegistryEnv::registry_stores(&cfg).expect("the stores");
    let silent = files_read_silently(&stores, &reg);
    assert!(
        silent.is_empty(),
        "tables that gave neither a row nor a refusal: {silent:?}"
    );
    assert!(
        rows > 0 || !refusals.is_empty(),
        "nothing was read and nothing refused, so the registry directory holds no source"
    );

    let (view, cycles) = mockspace::registry::resolve_data(
        &reg,
        &cfg.registry_roots,
        &cfg.repo_root,
        &cfg.docs_dir,
        &cfg,
    );
    let rows_refs = mockspace::registry::validate_row_references(&view, kinds);
    let provenance = mockspace::registry::validate_provenance(
        &cfg.repo_root,
        &cfg.registry_roots,
        &cfg.frozen_roots,
        &view,
        kinds,
    );
    for f in cycles.iter().chain(&rows_refs).chain(&provenance) {
        eprintln!("finding [{}] {}", f.kind, f.message);
    }
    eprintln!(
        "cycles: {}, row references: {}, citations: {}",
        cycles.len(),
        rows_refs.len(),
        provenance.len()
    );
    if let Ok(text) = std::fs::read_to_string(&cfg.config_path) {
        let unknown = mockspace::registry::config_unknown_keys(&text);
        eprintln!("config unknown keys: {}", unknown.len());
        for f in &unknown {
            eprintln!("  {}", f.message);
        }
    }
}

/// A table of a registry file: the name it is written under, and the lines it spans.
struct FileTable {
    name:  String,
    first: u32,
    last:  u32,
}

/// The lines of `text` the byte `at` and the end of `range` fall on, counted from 1.
fn lines_of(text: &str, range: &std::ops::Range<usize>) -> (u32, u32) {
    let line = |at: usize| {
        let end = at.min(text.len());
        u32::try_from(
            text.as_bytes()[.. end]
                .iter()
                .filter(|b| **b == b'\n')
                .count()
                + 1,
        )
        .unwrap_or(u32::MAX)
    };
    (line(range.start), line(range.end.saturating_sub(1)))
}

/// Every table `text` holds at its top level, a `[[kind]]` entry or a `[kind]` table, read as TOML,
/// so a `[[` inside a string or a comment is none. A text that does not read as TOML is one table
/// spanning the whole of it.
fn tables_of(text: &str) -> Vec<FileTable> {
    let Ok(doc) = toml_edit::ImDocument::parse(text) else {
        return vec![FileTable {
            name:  "(the file)".into(),
            first: 1,
            last:  u32::MAX,
        }];
    };
    let mut out = Vec::new();
    for (name, item) in doc.as_table() {
        let tables: Vec<&toml_edit::Table> = match item {
            toml_edit::Item::ArrayOfTables(a) => a.iter().collect(),
            toml_edit::Item::Table(t) => vec![t],
            _ => Vec::new(),
        };
        for t in tables {
            if let Some(range) = t.span() {
                let (first, last) = lines_of(text, &range);
                out.push(FileTable {
                    name: name.to_string(),
                    first,
                    last,
                });
            }
        }
    }
    out
}

/// Every table of every file of `stores` that gave `reg` neither a row nor a refusal at one of its
/// own lines, as `<path under the registry root>: <table name> at line <n>`. A second table of a
/// file that was read in part is named, and so is the table of a file read not at all.
fn files_read_silently(
    stores: &mockspace::registry::RegistryStores,
    reg: &mockspace::registry::Registry<mockspace::registry::Closed>,
) -> Vec<String> {
    let place = |rel: &str| {
        rel.split('/')
            .fold(stores.root().to_path_buf(), |p, part| p.join(part))
            .to_string_lossy()
            .into_owned()
    };
    let mut silent = Vec::new();
    for rel in stores.files().expect("the registry directory lists") {
        let bytes = stores.read(&rel).ok().flatten().unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let at = place(&rel);
        let given: Vec<u32> = reg
            .rows()
            .map(|r| r.place())
            .chain(reg.refusals().iter().filter_map(|r| r.place()))
            .filter(|p| p.file() == at)
            .map(|p| p.line())
            .collect();
        for t in tables_of(&text) {
            if !given.iter().any(|l| (t.first ..= t.last).contains(l)) {
                silent.push(format!("{rel}: {} at line {}", t.name, t.first));
            }
        }
    }
    silent
}

/// The detection the run over a consumer is held to names a file that gave neither a row nor a
/// refusal: here one never handed to the gather. The control hands both files over.
#[test]
fn a_file_that_gave_neither_a_row_nor_a_refusal_is_named() {
    let row = "[[law]]\nid = \"one\"\nname = \"x\"\n";
    let dir = fixture(LAW, &[
        ("a.toml", row),
        ("b/c.toml", &row.replace("one", "two")),
    ]);
    let cfg = mockspace::config::Config::from_dir(dir.path());
    let stores = mockspace::registry::RegistryEnv::registry_stores(&cfg).unwrap();
    let both = mockspace::registry::load_registry_for(&cfg).unwrap();
    assert!(
        files_read_silently(&stores, &both).is_empty(),
        "the control: both files read"
    );
    let mut only_a = mockspace::registry::Registry::new(cfg.registry_kinds.clone());
    let a = stores.root().join("a.toml");
    only_a.gather(
        &mockspace::registry::Origin::Own,
        &mockspace::registry::Table,
        &a.to_string_lossy(),
        row.as_bytes(),
    );
    assert_eq!(files_read_silently(&stores, &only_a.close()), [
        "b/c.toml: law at line 1"
    ]);
}

/// The run judges per table: a file whose first table was read and whose second table the gather
/// never saw is named by the second, at its line. The control hands over both.
#[test]
fn a_second_table_of_a_file_that_gave_neither_a_row_nor_a_refusal_is_named() {
    let first = "[[law]]\nid = \"one\"\nname = \"x\"\n";
    let both = format!("{first}\n[[law]]\nid = \"two\"\nname = \"y\"\n");
    let dir = fixture(LAW, &[("a.toml", &both)]);
    let cfg = mockspace::config::Config::from_dir(dir.path());
    let stores = mockspace::registry::RegistryEnv::registry_stores(&cfg).unwrap();
    let whole = mockspace::registry::load_registry_for(&cfg).unwrap();
    assert!(
        files_read_silently(&stores, &whole).is_empty(),
        "the control: both tables read"
    );
    let mut in_part = mockspace::registry::Registry::new(cfg.registry_kinds.clone());
    let a = stores.root().join("a.toml");
    in_part.gather(
        &mockspace::registry::Origin::Own,
        &mockspace::registry::Table,
        &a.to_string_lossy(),
        first.as_bytes(),
    );
    assert_eq!(files_read_silently(&stores, &in_part.close()), [
        "a.toml: law at line 5"
    ]);
}

/// A `[[` that is no table, in a comment or in a string, is no table that went unread. The control
/// is the same header written as a table, which is named.
#[test]
fn a_header_inside_a_comment_or_a_string_is_no_table() {
    let dir = fixture(LAW, &[
        ("notes.toml", "# the `[[law]]` tables are in rows.toml\n"),
        (
            "rows.toml",
            "[[law]]\nid = \"one\"\nname = \"see [[law]] and\\n[[law]]\"\n",
        ),
    ]);
    let cfg = mockspace::config::Config::from_dir(dir.path());
    let stores = mockspace::registry::RegistryEnv::registry_stores(&cfg).unwrap();
    let reg = mockspace::registry::load_registry_for(&cfg).unwrap();
    assert_eq!(files_read_silently(&stores, &reg), Vec::<String>::new());

    let dir = fixture(LAW, &[(
        "notes.toml",
        "# a comment\n[[law]]\nid = \"one\"\nname = \"x\"\n",
    )]);
    let cfg = mockspace::config::Config::from_dir(dir.path());
    let stores = mockspace::registry::RegistryEnv::registry_stores(&cfg).unwrap();
    let none = mockspace::registry::Registry::new(cfg.registry_kinds.clone()).close();
    assert_eq!(files_read_silently(&stores, &none), [
        "notes.toml: law at line 2"
    ]);
}

fn fixture(config: &str, files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = mockspace_manifest::scratch::tempdir().expect("a temporary tree");
    let mock = dir.path();
    std::fs::write(mock.join("mockspace.toml"), config).unwrap();
    for (rel, text) in files {
        let at = mock.join("registry").join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    dir
}

const LAW: &str = "[[registry.namespace]]\nkey = \"law\"\ntitle = \"Law\"\n\n[[registry.namespace.field]]\nname = \"name\"\ntype = \"string\"\n";

/// A row the loader once dropped in silence, a row with no `id`, is refused by name wherever its
/// file sits and whatever the file is called. The control is the same row with its `id`, which
/// loads.
#[test]
fn a_row_with_no_id_is_refused_wherever_it_sits() {
    for rel in ["law.toml", "law/2026/deep.toml", "everything.toml"] {
        let dir = fixture(LAW, &[(rel, "[[law]]\nname = \"no id\"\n")]);
        let cfg = mockspace::config::Config::from_dir(dir.path());
        assert_eq!(refused_kinds(&cfg), ["missing-id"], "{rel}");
        let dir = fixture(LAW, &[(rel, "[[law]]\nid = \"one\"\nname = \"an id\"\n")]);
        let cfg = mockspace::config::Config::from_dir(dir.path());
        assert!(
            refused_kinds(&cfg).is_empty(),
            "{rel}: the control row did not load"
        );
        let reg = mockspace::registry::load_registry_for(&cfg).unwrap();
        assert_eq!(reg.rows().count(), 1, "{rel}");
    }
}

/// A table written `[law]` where `[[law]]` was meant holds no rows, and is refused as `not-rows`
/// rather than passed over.
#[test]
fn a_plain_table_where_an_array_was_meant_is_refused() {
    let dir = fixture(LAW, &[("law.toml", "[law]\nid = \"one\"\nname = \"x\"\n")]);
    let cfg = mockspace::config::Config::from_dir(dir.path());
    assert_eq!(refused_kinds(&cfg), ["not-rows"]);
}

/// A citation naming a file that is not there is a finding; the one naming a file that is, is not.
#[test]
fn a_citation_that_resolves_to_nothing_is_a_finding() {
    let dir = fixture(
        "[ref.roots.notes]\npath = \"notes\"\n\n[[registry.namespace]]\nkey = \"ruling\"\ntitle = \"Ruling\"\n\n[[registry.namespace.field]]\nname = \"provenance\"\ntype = \"ref[]\"\n",
        &[(
            "ruling.toml",
            "[[ruling]]\nid = \"k1\"\nprovenance = [\"notes::present::a_heading\"]\n\n\
             [[ruling]]\nid = \"k2\"\nprovenance = [\"notes::absent::a_heading\"]\n",
        )],
    );
    let mock = dir.path();
    std::fs::create_dir_all(mock.join("notes")).unwrap();
    std::fs::write(
        mock.join("notes/present.md"),
        "# A heading\n\nSomething to cite.\n",
    )
    .unwrap();
    let cfg = mockspace::config::Config::from_dir(mock);
    let reg = mockspace::registry::load_registry_for(&cfg).expect("the registry reads");
    assert_eq!(reg.rows().count(), 2, "the fixture's own rows did not load");
    let findings = mockspace::registry::validate_provenance(
        &cfg.repo_root,
        &cfg.registry_roots,
        &cfg.frozen_roots,
        &mockspace::registry::TextView::of(&reg),
        &cfg.registry_kinds,
    );
    assert_eq!(
        findings.len(),
        1,
        "one of the two citations names a file that is not there, so exactly one finding is \
         expected. Zero means the resolver inspected nothing; two means it rejected the citation \
         that does resolve. Got: {findings:?}"
    );
    assert!(findings[0].message.contains("k2"), "{:?}", findings[0]);
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
