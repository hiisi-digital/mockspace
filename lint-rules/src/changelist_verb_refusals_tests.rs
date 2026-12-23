//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which gate refuses a file, and whose work the file is, as `gate_refusals` says them.

use std::path::Path;
use std::process::Command;

use super::{Differs, Gate, GateRefusal, Work, gate_refusals};
use crate::changelist_helpers::Phase;
use crate::src_layout::NO_REF_FILES;

const SOURCE: &str = "crates/x/src/lib.rs";
const TEMPLATE: &str = "crates/x/DESIGN.md.tmpl";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git is on PATH");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A repository holding one crate with a source file and a design template, both then changed: the
/// source staged and the template left untracked beside its own new sibling.
fn changed_crate() -> tempfile::TempDir {
    let dir = mockspace_manifest::scratch::tempdir().expect("a temp dir");
    let root = dir.path();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "t@example.invalid"]);
    git(root, &["config", "user.name", "t"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    std::fs::create_dir_all(root.join("crates/x/src")).unwrap();
    std::fs::write(root.join(SOURCE), "pub struct X;\n").unwrap();
    std::fs::write(root.join(TEMPLATE), "# x\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "seed"]);
    std::fs::write(root.join(SOURCE), "pub struct X;\npub struct Y;\n").unwrap();
    git(root, &["add", SOURCE]);
    std::fs::write(root.join(TEMPLATE), "# x, edited\n").unwrap();
    dir
}

fn refused_in(root: &Path, phase: Phase) -> Vec<GateRefusal> {
    let reading = crate::Reading::new(root);
    gate_refusals(
        &reading.view(),
        root,
        &[root.join("crates")],
        &NO_REF_FILES,
        phase,
    )
}

fn refusal(file: &str, how: Differs, gate: Gate, work: Work) -> GateRefusal {
    GateRefusal {
        file: file.to_string(),
        how,
        gate,
        work,
    }
}

/// Whose work a refused file is comes from the gate that refused it, in each phase, and not from the
/// ending of its name: source is what `changelist-required` and the source half of `changelist-lock`
/// refuse, a template what `changelist-doc-gate` and the doc half of `changelist-lock` do.
#[test]
fn a_refused_file_is_source_or_template_by_the_gate_that_refused_it() {
    let dir = changed_crate();
    let source = |gate| refusal(SOURCE, Differs::Staged, gate, Work::Source);
    let template = |gate| refusal(TEMPLATE, Differs::Unstaged, gate, Work::Template);
    // DOC takes templates and refuses source; IMPL takes source and refuses templates, DRAFT and
    // CLOSED refuse both.
    assert_eq!(refused_in(dir.path(), Phase::Doc), [source(Gate::Required)]);
    assert_eq!(refused_in(dir.path(), Phase::Src), [template(
        Gate::DocGate
    )]);
    for phase in [Phase::SrcPlan, Phase::Done] {
        assert_eq!(
            refused_in(dir.path(), phase),
            [source(Gate::Required), template(Gate::DocGate)],
            "{}",
            phase.label()
        );
    }
}
