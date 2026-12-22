use std::path::{Path, PathBuf};
use std::process::Command;

use super::registry_scope::*;
use crate::LintMode;
use crate::registry::{GateScope, Kinds, Layer, RegistryFinding};

fn finding(kind: &'static str, gate: GateScope) -> RegistryFinding {
    RegistryFinding {
        kind,
        message: "m".into(),
        // Where it prints from. Set on every finding here, to show it decides nothing.
        source: Some(PathBuf::from("/r/a.toml")),
        line: Some(1),
        gate,
    }
}

fn when_changed(file: &str) -> GateScope {
    GateScope::WhenChanged(PathBuf::from(file))
}

fn files(paths: &[&str]) -> Changed {
    Changed::Files(paths.iter().map(PathBuf::from).collect())
}

/// Every scope against every kind of run. The rows that must fail are the `Error` ones for
/// `WhenChanged`, and every `Always` row: a duplicate that names a file nobody changed still
/// gates.
#[test]
fn the_verdict_is_decided_by_the_scope_and_the_changed_files() {
    use Verdict::{Error, Warning};
    let runs: [(&str, Changed); 5] = [
        ("a plain run", Changed::NotCommit),
        ("the file changed", files(&["/r/a.toml"])),
        ("another file changed", files(&["/r/b.toml"])),
        ("nothing changed", files(&[])),
        ("git could not say", Changed::Unknown),
    ];
    let expected: [(GateScope, [Verdict; 5]); 2] = [
        (when_changed("/r/a.toml"), [
            Warning, Error, Warning, Warning, Error,
        ]),
        (GateScope::Always, [Error, Error, Error, Error, Error]),
    ];
    for (scope, verdicts) in expected {
        for ((what, changed), want) in runs.iter().zip(verdicts) {
            let f = finding("k", scope.clone());
            assert_eq!(verdict(&f, changed), want, "{scope:?} on {what}");
        }
    }
}

// Mutation: give every record the severity `error`.
#[test]
fn a_registry_finding_is_recorded_as_a_gate_finding() {
    let findings = vec![
        finding("duplicate-id", GateScope::Always),
        finding("unknown-row-reference", when_changed("/r/b.toml")),
        RegistryFinding {
            source: None,
            line: None,
            ..finding("undeclared-namespace", GateScope::Always)
        },
    ];

    let recorded = gate_findings(&findings, &files(&["/r/a.toml"]));

    let lines: Vec<String> = recorded
        .iter()
        .map(crate::gate_report::Finding::line)
        .collect();
    assert_eq!(
        lines,
        [
            "error\tduplicate-id\t/r/a.toml:1\tm",
            "warn\tunknown-row-reference\t/r/a.toml:1\tm",
            "error\tundeclared-namespace\t-:0\tm",
        ],
        "one record each, at the severity its verdict gives, in the form the report parses"
    );
    assert!(
        recorded
            .iter()
            .all(|f| crate::gate_report::Finding::parse(&f.line()).is_some()),
        "and every record reads back"
    );
}

#[test]
fn report_counts_the_gated_and_the_demoted() {
    let fs = || {
        vec![
            finding("unknown-row-reference", when_changed("/r/a.toml")),
            finding("unknown-row-reference", when_changed("/r/b.toml")),
            finding("duplicate-id", GateScope::Always),
        ]
    };
    assert_eq!(report_into(fs(), &files(&["/r/a.toml"]), None), (2, 1));
    assert_eq!(report_into(fs(), &Changed::NotCommit, None), (1, 2));
    assert_eq!(report_into(fs(), &Changed::Unknown, None), (3, 0));
}

// The call that records is what a gate hook's report reads the registry check's cause from.
// Mutation: remove the call that records the findings in the file.
#[test]
fn a_registry_check_records_what_it_prints_in_the_findings_file_it_is_given() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("findings");
    let findings = || {
        vec![
            finding("duplicate-id", GateScope::Always),
            finding("unknown-row-reference", when_changed("/r/b.toml")),
        ]
    };

    let counts = report_into(findings(), &files(&["/r/a.toml"]), Some(&file));

    assert_eq!(counts, (1, 1));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "error\tduplicate-id\t/r/a.toml:1\tm\nwarn\tunknown-row-reference\t/r/a.toml:1\tm\n",
        "one line each, appended to the file the hook named"
    );

    // control: where the hook named no file, nothing is written to the one that exists
    report_into(findings(), &files(&["/r/a.toml"]), None);
    assert_eq!(std::fs::read_to_string(&file).unwrap().lines().count(), 2);
}

fn spike() -> Kinds {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  "[[registry.namespace]]\nkey = \"spike\"\n",
    }]);
    assert!(
        refused.is_empty(),
        "control: the declaration is fit: {refused:?}"
    );
    kinds
}

/// The finding `validate` makes for a slug declared in two files, with only the second file
/// staged. It names the first file, so a scope inferred from `source` would warn here.
#[test]
fn a_duplicate_with_only_its_second_file_staged_still_gates() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = d.path().join("registry");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.toml"), "[[spike]]\nid = \"one\"\n").unwrap();
    std::fs::write(dir.join("b.toml"), "[[spike]]\nid = \"one\"\n").unwrap();
    let nss = spike();
    let reg = crate::registry::load_registry_in_dir(d.path(), &nss).unwrap();
    let found = crate::registry::validate(&reg);
    let dup: Vec<_> = found
        .into_iter()
        .filter(|f| f.kind == "duplicate-id")
        .collect();
    assert_eq!(dup.len(), 1, "{dup:?}");
    let second = Changed::Files(vec![dir.join("b.toml")]);
    assert_eq!(verdict(&dup[0], &second), Verdict::Error);
    assert_eq!(verdict(&dup[0], &Changed::NotCommit), Verdict::Error);
    assert_eq!(report(dup, &Changed::Files(vec![])), (1, 0));
}

fn git(dir: &Path, args: &[&str]) {
    let s = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap();
    assert!(s.success(), "git {args:?}");
}

fn repo() -> tempfile::TempDir {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    git(d.path(), &["init", "-q"]);
    d
}

#[test]
fn the_commit_scope_is_what_the_index_changes() {
    let d = repo();
    let root = d.path();
    std::fs::write(root.join("a.toml"), "x").unwrap();
    std::fs::write(root.join("b.toml"), "x").unwrap();
    git(root, &["add", "a.toml"]);
    let Changed::Files(paths) = Changed::of_run(LintMode::Commit, root) else {
        panic!("a commit run reads the index");
    };
    assert_eq!(paths, vec![root.join("a.toml")]);
    // the control: a plain run reads nothing
    assert!(matches!(
        Changed::of_run(LintMode::Build, root),
        Changed::NotCommit
    ));
}

#[test]
fn the_push_scope_is_what_the_commits_not_on_a_remote_change() {
    let remote = mockspace_manifest::scratch::tempdir().unwrap();
    git(remote.path(), &["init", "-q", "--bare"]);
    let d = repo();
    let root = d.path();
    git(root, &[
        "remote",
        "add",
        "origin",
        remote.path().to_str().unwrap(),
    ]);
    std::fs::write(root.join("pushed.toml"), "x").unwrap();
    git(root, &["add", "pushed.toml"]);
    git(root, &["commit", "-qm", "first"]);
    git(root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(root, &["fetch", "-q", "origin"]);
    std::fs::write(root.join("local.toml"), "x").unwrap();
    git(root, &["add", "local.toml"]);
    git(root, &["commit", "-qm", "second"]);
    let Changed::Files(paths) = Changed::of_run(LintMode::Push, root) else {
        panic!("a push run reads the unpushed commits");
    };
    // the file of the pushed commit is absent: it is already on a remote
    assert_eq!(paths, vec![root.join("local.toml")]);
}

#[test]
fn a_run_whose_files_git_cannot_name_gates_everything() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    // a `.git` that is not a repository, as a fixture without `git init` has
    std::fs::create_dir(d.path().join(".git")).unwrap();
    for mode in [LintMode::Commit, LintMode::Push] {
        assert!(
            matches!(Changed::of_run(mode, d.path()), Changed::Unknown),
            "{mode:?}"
        );
    }
}

/// `git commit -a` commits a temporary index and leaves `.git/index` alone, so only the index the
/// hook was handed holds the edit. The control is the same call without it.
#[test]
fn the_commit_scope_reads_the_index_the_hook_was_given() {
    let d = repo();
    let root = d.path();
    std::fs::write(root.join("a.toml"), "x").unwrap();
    git(root, &["add", "a.toml"]);
    git(root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("a.toml"), "edited").unwrap();
    std::fs::copy(root.join(".git/index"), root.join(".git/next-index")).unwrap();
    let s = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["add", "-u"])
        .env("GIT_INDEX_FILE", root.join(".git/next-index"))
        .status()
        .unwrap();
    assert!(s.success());
    let temporary = Path::new(".git/next-index");
    let Changed::Files(with) = Changed::of_run_with_index(LintMode::Commit, root, Some(temporary))
    else {
        panic!("a commit run reads an index");
    };
    assert_eq!(with, vec![root.join("a.toml")]);
    let Changed::Files(without) = Changed::of_run_with_index(LintMode::Commit, root, None) else {
        panic!("a commit run reads an index");
    };
    assert!(
        without.is_empty(),
        "the default index holds no edit: {without:?}"
    );
}

/// A merge commit lists no file by default. What it brought in from a branch already on a remote
/// is its diff against the first parent.
#[test]
fn the_push_scope_sees_a_merge_of_a_branch_a_remote_has() {
    let remote = mockspace_manifest::scratch::tempdir().unwrap();
    git(remote.path(), &["init", "-q", "--bare"]);
    let d = repo();
    let root = d.path();
    git(root, &[
        "remote",
        "add",
        "origin",
        remote.path().to_str().unwrap(),
    ]);
    std::fs::write(root.join("base.toml"), "x").unwrap();
    git(root, &["add", "base.toml"]);
    git(root, &["commit", "-qm", "base"]);
    git(root, &["branch", "-M", "dev"]);
    git(root, &["push", "-q", "origin", "dev"]);
    git(root, &["checkout", "-qb", "feature"]);
    std::fs::write(root.join("cites.toml"), "x").unwrap();
    git(root, &["add", "cites.toml"]);
    git(root, &["commit", "-qm", "feature"]);
    git(root, &["push", "-q", "origin", "feature"]);
    git(root, &["checkout", "-q", "dev"]);
    std::fs::write(root.join("other.toml"), "x").unwrap();
    git(root, &["add", "other.toml"]);
    git(root, &["commit", "-qm", "other"]);
    git(root, &["push", "-q", "origin", "dev"]);
    git(root, &["fetch", "-q", "origin"]);
    git(root, &["merge", "-q", "--no-ff", "-m", "merge", "feature"]);
    let Changed::Files(paths) = Changed::of_run(LintMode::Push, root) else {
        panic!("a push run reads the unpushed commits");
    };
    assert_eq!(paths, vec![root.join("cites.toml")]);
}

/// The gate each unresolved reference of a templated document takes, and whether its finding says
/// how the older spelling is migrated: one row for each arm.
fn dangling_of(found: &str) -> (GateScope, bool) {
    let namespaces = std::collections::BTreeSet::from(["spike", "ember-renderer"]);
    let out = dangling(
        "DOC.md",
        &[found],
        Some(Path::new("/r/DOC.md.tmpl")),
        &namespaces,
    );
    assert_eq!(out.len(), 1, "{found}: {out:?}");
    let hint = out[0]
        .message
        .contains("`cargo mock migrate references-to-letkajenkka` rewrites");
    (out[0].gate.clone(), hint)
}

// A reference to a row is scoped to its template, and a spelling the reference migration reads as a
// row reference before the standard keeps that scope (provisional, in the design); any other text
// the standard refuses gates every run. Both refused arms say how the older spelling is migrated,
// and a reference the standard reads does not.
//
// Mutation: reading the root with the standard alone, as the gate did, gates the legacy row
// reference on every run; reading it by cutting at the separator scopes `spike::No-Such`, which the
// migration does not rewrite; dropping the hint leaves both refused arms silent on the way out; a
// hint decided by the standard alone tells a hyphenated namespace's valid reference to migrate.
#[test]
fn a_legacy_row_reference_keeps_the_template_scope_and_other_refused_text_gates_every_run() {
    let template = when_changed("/r/DOC.md.tmpl");
    let table: [(&str, GateScope, bool); 7] = [
        ("{{ spike::no_such_row }}", template.clone(), false),
        ("{{ ember-renderer::no_such_row }}", template.clone(), false),
        ("{{ spike :: no_such_row }}", template.clone(), true),
        ("{{spike ::no_such_row}}", template.clone(), true),
        ("{{ spike::No-Such }}", GateScope::Always, true),
        ("{{ Nope :: x }}", GateScope::Always, true),
        ("{{ crates::nope }}", GateScope::Always, false),
    ];
    for (found, gate, hint) in table {
        assert_eq!(dangling_of(found), (gate, hint), "{found}");
    }
}

// A computed document has no template to scope a row reference to, so every finding of it gates.
#[test]
fn a_computed_document_gates_every_reference() {
    let namespaces = std::collections::BTreeSet::from(["spike"]);
    let out = dangling(
        "DOC.md",
        &["{{ spike::x }}", "{{ spike :: y }}", "{{ Nope :: z }}"],
        None,
        &namespaces,
    );
    assert!(out.iter().all(|f| f.gate == GateScope::Always), "{out:?}");
    assert_eq!(out.len(), 2, "{out:?}");
}

/// Every registry finding is printed by one function, its place once, before the message.
#[test]
fn a_finding_is_printed_with_its_place_once() {
    let mut f = finding("wrong-type", GateScope::Always);
    f.line = Some(7);
    assert_eq!(
        printed(&f, Verdict::Error),
        "  ERROR [wrong-type] /r/a.toml:7: m"
    );
    f.line = None;
    assert_eq!(
        printed(&f, Verdict::Warning),
        "  warning [wrong-type] /r/a.toml: m"
    );
    f.source = None;
    assert_eq!(printed(&f, Verdict::Error), "  ERROR [wrong-type]: m");
}
