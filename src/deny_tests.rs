//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::BTreeSet;
use std::fs;

use super::*;

/// The first line of every test that runs `cargo deny` for real: names the tool
/// when it is missing, where `check()` would return `Ok` having done nothing and
/// the test would fail on a message about something else.
fn require_cargo_deny() {
    assert!(
        cargo_deny_installed(),
        "this test needs `cargo-deny` on PATH and it is not installed: \
         `cargo install cargo-deny --locked`"
    );
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

#[test]
fn workspace_roots_finds_nested_and_skips_build_dirs() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    // root workspace, a nested mock/ workspace, a plain member package, and a
    // stray workspace manifest under target/ that must be skipped.
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    write(&root.join("mock/Cargo.toml"), "[workspace]\nmembers = []\n");
    write(
        &root.join("mock/crates/foo/Cargo.toml"),
        "[package]\nname = \"foo\"\n",
    );
    write(&root.join("target/junk/Cargo.toml"), "[workspace]\n");

    let found: BTreeSet<PathBuf> = workspace_roots(root).into_iter().collect();
    let expected: BTreeSet<PathBuf> = [root.to_path_buf(), root.join("mock")]
        .into_iter()
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn check_skips_when_no_config() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    // no deny.toml at the root: check is a no-op, never blocks.
    let actions = check(tmp.path(), true).unwrap();
    assert!(actions.is_empty());
}

#[test]
fn check_disabled_is_noop() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    write(&tmp.path().join("deny.toml"), "[licenses]\n");
    // disabled: returns Ok with no actions even though a config exists.
    assert!(check(tmp.path(), false).unwrap().is_empty());
}

#[test]
fn workspace_roots_skips_every_vcs_and_vendor_dir() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    // a stray workspace manifest under each skipped dir must not surface.
    for skipped in ["target", ".git", "node_modules", ".cargo"] {
        write(
            &root.join(skipped).join("Cargo.toml"),
            "[workspace]\nmembers = []\n",
        );
    }
    let found: BTreeSet<PathBuf> = workspace_roots(root).into_iter().collect();
    assert_eq!(found, [root.to_path_buf()].into_iter().collect());
}

#[test]
fn workspace_roots_respects_depth_bound() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    // a workspace manifest nested one level past the depth-8 cap is not found.
    let deep = root.join("a/b/c/d/e/f/g/h/i");
    write(&deep.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    let found: BTreeSet<PathBuf> = workspace_roots(root).into_iter().collect();
    assert!(!found.contains(&deep));
    assert!(found.contains(root));
}

#[test]
fn rel_renders_root_as_dot() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    assert_eq!(rel(root, root), ".");
    assert_eq!(rel(root, &root.join("mock")), "mock");
}

#[cfg(unix)]
#[test]
fn workspace_roots_does_not_traverse_symlinked_dirs() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    // a real workspace outside the tree, reachable only via a symlink.
    let outside = tmp.path().parent().unwrap().join("deny_symlink_target");
    write(&outside.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    std::os::unix::fs::symlink(&outside, root.join("linked")).unwrap();
    let found: BTreeSet<PathBuf> = workspace_roots(root).into_iter().collect();
    // only the real root; the symlinked workspace is not traversed.
    assert_eq!(found, [root.to_path_buf()].into_iter().collect());
    fs::remove_dir_all(&outside).ok();
}

#[test]
fn a_workspace_with_no_members_has_no_package_graph() {
    // The shape a repository has when every crate carries its own
    // `[workspace]` so none of them reaches a consumer's graph. cargo-deny
    // exits non-zero here before reading a licence, and reading that as a
    // violation blocks a push over a layout somebody chose.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    write(
        &tmp.path().join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = []\n",
    );
    assert!(matches!(package_graph(tmp.path()), PackageGraph::Empty));
}

#[test]
fn a_manifest_that_cannot_be_read_is_not_an_empty_one() {
    // The state that makes this an enum. A workspace naming a member that
    // does not exist used to block with the wrong reason, and skipping on it
    // instead would push with nothing checked and log that there was
    // nothing to check. Neither is honest; the graph is simply unknown.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    write(
        &tmp.path().join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"nonexistent\"]\n",
    );
    assert!(matches!(
        package_graph(tmp.path()),
        PackageGraph::Unreadable
    ));
}

#[test]
#[ignore = "needs cargo-deny"]
fn an_unreadable_graph_blocks_rather_than_skipping() {
    require_cargo_deny();
    // And the caller has to act on the distinction, not merely receive it.
    // End-to-end through `check()`, which returns `Ok` with no work done
    // the moment cargo-deny is absent, so this needs the tool installed to
    // exercise the loop at all; `decide_root_action` covers the same
    // distinction without it, in `decide_root_action_blocks_only_a_non_spike_unreadable_graph`.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    write(&tmp.path().join("deny.toml"), "[licenses]\n");
    write(
        &tmp.path().join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"nonexistent\"]\n",
    );
    let err = check(tmp.path(), true).expect_err("an unreadable graph has to block");
    assert!(
        err.contains("could not read"),
        "blocked, but named the wrong reason: {err}"
    );
}

#[test]
fn a_spike_tree_is_named_by_a_whole_path_component() {
    let spike = |p: &str| is_a_spike_tree(Path::new(p));

    // Positive: a `research` component, plain or nested under it,
    // including a sketch, which lives under `research/sketches/`.
    assert!(spike("mock/research/202608151700_probes/03_csv"));
    assert!(spike("mock/research/sketches/a_topic"));
    assert!(spike("research"));

    // Negative, and the substring case that a naive `contains` would get
    // wrong: a shipped crate whose name merely starts with `research` is
    // not a spike tree, and blocking is the right answer there.
    assert!(!spike("mock/crates/researcher"));
    assert!(!spike("mock/crates/bench-core"));
    assert!(!spike(""));

    // `sketches` on its own, with no `research` component above it, is
    // not a spike tree. The skip is unconditional now (finding 4), so a
    // name this wide would silently exempt a legitimately shipped
    // `sketches` crate outside `research/` from the whole gate.
    assert!(!spike("tools/sketches/x"));
    assert!(!spike("mock/crates/sketches-of-spain/src"));

    // The root itself, which is what `under` answers when a path does not
    // sit below the repo. Not a spike tree, so such a root blocks.
    assert!(!spike("."));
}

#[test]
fn a_root_outside_the_repo_is_not_read_as_a_spike_tree() {
    // `under` is what keeps a component from above the repository out of
    // the decision. Without it an absolute path whose parent directory
    // happens to be called `research` would skip the gate.
    let outside = Path::new("/home/research/thing");
    assert!(is_a_spike_tree(outside), "the component really is there");
    assert!(!is_a_spike_tree(&under(Path::new("/srv/repo"), outside)));
}

// `decide_root_action` needs neither `cargo` nor `cargo-deny`: it is a
// pure function over an already-computed `PackageGraph`, so every branch
// runs unconditionally, unlike the `check()`-level tests below that need
// the tool installed to reach the loop at all.

#[test]
fn decide_root_action_skips_a_spike_tree_whatever_its_graph_state() {
    // The behaviour finding 4 moved to the top of the loop: `spike`
    // decides the outcome outright, so every `PackageGraph` variant
    // driven through `spike = true` comes back the same way.
    for graph in [PackageGraph::Present, PackageGraph::Empty, PackageGraph::Unreadable] {
        assert_eq!(
            decide_root_action(true, graph),
            RootAction::Skip(SkipReason::SpikeTree),
            "a spike tree must skip regardless of its graph state"
        );
    }
}

#[test]
fn decide_root_action_skips_a_non_spike_empty_graph() {
    assert_eq!(
        decide_root_action(false, PackageGraph::Empty),
        RootAction::Skip(SkipReason::EmptyGraph)
    );
}

#[test]
fn decide_root_action_blocks_only_a_non_spike_unreadable_graph() {
    assert_eq!(
        decide_root_action(false, PackageGraph::Unreadable),
        RootAction::Block
    );
}

#[test]
fn decide_root_action_runs_deny_on_a_non_spike_present_graph() {
    assert_eq!(
        decide_root_action(false, PackageGraph::Present),
        RootAction::RunDeny
    );
}

#[test]
#[ignore = "needs cargo-deny"]
fn an_unreadable_spike_tree_is_skipped_while_an_unreadable_crate_blocks() {
    require_cargo_deny();
    // The case a single-root fixture cannot express, and the reason this
    // one is built with four. Measured on mockspace itself: 23 roots, 7
    // unreadable, every one of them a committed probe under
    // `mock/research/`. Blocking on those gates the repository on the state
    // of its own audit trail, so the reaction has to depend on where the
    // root sits rather than only on what cargo said about it.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("deny.toml"), "[licenses]\n");
    // a readable root, so the loop reaches the others
    write(
        &root.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = []\n",
    );
    // unreadable, and part of the audit trail
    write(
        &root.join("mock/research/p1/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"nonexistent\"]\n",
    );
    // unreadable, and shipped
    write(
        &root.join("mock/crates/shipped/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"nonexistent\"]\n",
    );

    // The shipped one still blocks: the point is not that unreadable became
    // harmless.
    let err = check(root, true).expect_err("an unreadable shipped root has to block");
    assert!(
        err.contains("mock/crates/shipped"),
        "blocked on the wrong root: {err}"
    );

    // With the shipped one removed, the spike tree alone does not block,
    // and says which root it skipped.
    fs::remove_dir_all(root.join("mock/crates")).unwrap();
    let actions = check(root, true).expect("a spike tree alone must not block");
    assert!(
        actions
            .iter()
            .any(|a| a.contains("mock/research/p1") && a.contains("spike tree")),
        "skipped silently rather than saying which root and why: {actions:?}"
    );

    // Every root accounted for, one line each. The assertion above passes on
    // an implementation that reaches the spike tree and drops a root
    // somewhere else in the loop, and dropping one is the failure that looks
    // exactly like success: the gate reports Ok and says nothing about the
    // root it never checked.
    assert_eq!(
        actions.len(),
        workspace_roots(root).len(),
        "a root produced no action line, so it was dropped rather than \
         checked or skipped: {actions:?}"
    );
}

/// A stand-in for `cargo` that records its arguments one to a line in `argv`
/// beside it, writes `stderr` to its standard error, `stdout` to its standard
/// output, and exits with `code`. Whatever it prints, the gate has to account
/// for: nothing it prints may reach the caller's own streams on a pass, and a
/// failure has to carry what explains it. Like cargo-deny, it puts the
/// diagnostics on stderr and the closing summary line on stdout.
fn stub_cargo(dir: &Path, stdout: &str, stderr: &str, code: i32) -> PathBuf {
    let path = dir.join("stub-cargo");
    let script = format!(
        "#!/usr/bin/env bash\nprintf '%s\\n' \"$@\" > '{argv}'\ncat <<'OUT'\n{stdout}OUT\ncat >&2 <<'ERR'\n{stderr}ERR\nexit {code}\n",
        argv = dir.join("argv").display(),
    );
    crate::test_exec::write_executable(&path, script.as_bytes());
    path
}

/// Runs the stub in `dir` the way the gate runs `cargo`.
fn run_stub(dir: &Path, cargo: &Path) -> Result<(), String> {
    run_deny_with(cargo.as_os_str(), dir, &dir.join("deny.toml"))
}

/// What cargo-deny prints for a graph with one rejected licence among many
/// warnings: the diagnostics rendered one after another, on stderr.
fn deny_diagnostics_with_one_error() -> String {
    let mut out = String::new();
    for n in 0 .. 300 {
        out.push_str(&format!(
            "warning[duplicate]: found 2 duplicate entries for crate 'dup{n}'\n   \u{250c}\u{2500} Cargo.lock:{n}:1\n   \u{2502}\n   \u{2502} dup{n} 1.0.0\n\n"
        ));
    }
    out.push_str(
        "error[rejected]: failed to satisfy license requirements\n   \u{250c}\u{2500} one/Cargo.toml:5:11\n   \u{2502}\n 5 \u{2502} license = \"MIT\"\n   \u{2502}           ^^^ rejected: license is not explicitly allowed\n\n",
    );
    out.push_str("warning[license-not-encountered]: license was not encountered\n\n");
    out
}

/// The summary line, which cargo-deny 0.20 writes to stdout.
const DENY_SUMMARY: &str = "advisories ok, bans ok, licenses FAILED, sources ok\n";

#[test]
#[cfg(target_os = "linux")]
fn a_clean_check_leaves_the_callers_streams_alone_whatever_it_printed() {
    // The stub notes in a file when its stderr or stdout is the very stream its
    // parent has, which is what inheriting them is. Returning Ok(()) says
    // nothing of that, since Ok(()) carries nothing: a pass that inherited
    // stderr poured tens of thousands of lines of warnings into a push. The
    // stub reads its own streams through `/proc/$$` and not `/proc/self`,
    // because inside a command substitution `/proc/self` is the `readlink`
    // process, whose stdout is the substitution's pipe and never the parent's.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let path = tmp.path().join("stub-cargo");
    let script = format!(
        "#!/usr/bin/env bash\nfor fd in 1 2; do\n  if [ \"$(readlink /proc/$$/fd/$fd)\" = \"$(readlink /proc/$PPID/fd/$fd)\" ]; then echo shared >> '{shared}'; fi\ndone\necho noise\necho noise >&2\nexit 0\n",
        shared = tmp.path().join("shared").display(),
    );
    crate::test_exec::write_executable(&path, script.as_bytes());
    assert_eq!(run_stub(tmp.path(), &path), Ok(()));
    assert!(
        !tmp.path().join("shared").exists(),
        "the check shared the caller's own stream, so what it printed on a pass reached it"
    );
}

#[test]
fn the_check_is_run_with_plain_colour_and_the_one_config() {
    // `--color never` is what keeps the headers the filter reads plain text
    // when CARGO_TERM_COLOR forces colour, and `check` with `--config` is what
    // makes it the repo's one config over every root. A stub that ignores its
    // arguments passes whatever they are, so they are read back.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cargo = stub_cargo(tmp.path(), "", "", 0);
    assert_eq!(run_stub(tmp.path(), &cargo), Ok(()));
    let argv = std::fs::read_to_string(tmp.path().join("argv")).unwrap();
    let config = tmp.path().join("deny.toml");
    assert_eq!(argv.lines().collect::<Vec<_>>(), [
        "deny",
        "--color",
        "never",
        "--config",
        config.to_str().unwrap(),
        "check"
    ]);
}

#[test]
fn a_failed_check_carries_its_errors_its_summary_and_its_status_and_no_warnings() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cargo = stub_cargo(
        tmp.path(),
        DENY_SUMMARY,
        &deny_diagnostics_with_one_error(),
        4,
    );
    let err = run_stub(tmp.path(), &cargo).expect_err("a non-zero exit is a failed check");
    assert!(
        err.contains("error[rejected]") && err.contains("license = \"MIT\""),
        "the error that explains the failure is missing:\n{err}"
    );
    assert!(
        err.contains("licenses FAILED"),
        "the summary line, which is on stdout, is missing:\n{err}"
    );
    assert!(
        err.contains("exited with status 4"),
        "the exit status is missing:\n{err}"
    );
    assert!(
        !err.contains("warning[duplicate]") && !err.contains("dup299"),
        "warnings reached the failure:\n{err}"
    );
    assert!(
        !err.contains("license-not-encountered"),
        "a warning after the error reached the failure:\n{err}"
    );
}

#[test]
fn an_error_block_ends_at_the_next_header_of_any_severity() {
    // Two error blocks with a note, a help and a warning between and after
    // them: what is kept is the two blocks, and none of the other three, which
    // is the difference between `note` and `help` being headers and being
    // lines of the error above them.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let stderr = "error[a]: first\n  first body\nnote[x]: a note\n  note body\nhelp: a help\n  help body\nerror[b]: second\n  second body\nwarning: a warning\n  warning body\n";
    let cargo = stub_cargo(tmp.path(), "", stderr, 4);
    let err = run_stub(tmp.path(), &cargo).expect_err("a non-zero exit is a failed check");
    for kept in ["error[a]: first", "first body", "error[b]: second", "second body"] {
        assert!(err.contains(kept), "{kept:?} was dropped:\n{err}");
    }
    for dropped in ["a note", "note body", "a help", "help body", "a warning", "warning body"] {
        assert!(!err.contains(dropped), "{dropped:?} was kept:\n{err}");
    }
}

#[test]
fn a_failure_with_no_error_diagnostic_carries_exactly_the_last_forty_lines() {
    // cargo-deny dying on something that is not a diagnostic (a fetch, a
    // panic, a manifest it cannot parse) has no `error[` block to keep, and
    // dropping it all would turn the failure into one that says nothing.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let noise: String = (1 ..= 100).map(|n| format!("noise-{n:03}\n")).collect();
    let cargo = stub_cargo(tmp.path(), "", &noise, 101);
    let err = run_stub(tmp.path(), &cargo).expect_err("a non-zero exit is a failed check");
    assert_eq!(
        err.lines().filter(|l| l.starts_with("noise-")).count(),
        FAILURE_TAIL_LINES,
        "{err}"
    );
    assert_eq!(FAILURE_TAIL_LINES, 40);
    assert!(
        err.contains("noise-100") && err.contains("noise-061"),
        "{err}"
    );
    assert!(
        !err.contains("noise-060"),
        "more than the tail was kept:\n{err}"
    );
    assert!(err.contains("exited with status 101"), "{err}");
}

#[test]
fn a_failure_that_printed_nothing_still_names_its_status() {
    // The blank reason: cargo-deny killed before it said anything left the
    // person blocked by a push with an empty message.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cargo = stub_cargo(tmp.path(), "", "", 1);
    let err = run_stub(tmp.path(), &cargo).expect_err("a non-zero exit is a failed check");
    assert_eq!(err, "cargo deny exited with status 1\n");
}

#[test]
fn a_cargo_that_cannot_run_is_a_failure_that_names_it() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let err = run_deny_with(
        tmp.path().join("no-such-cargo").as_os_str(),
        tmp.path(),
        &tmp.path().join("deny.toml"),
    )
    .expect_err("a program that is not there did not pass");
    assert!(err.contains("could not run"), "said:\n{err}");
}

#[test]
fn the_dependency_gate_runs_on_a_push_unless_a_claim_made_is_so() {
    // Off: not a push, or switched off in the config, whatever is claimed. Run: a
    // push with no claim made, or one that is not so. Stand down: a claim that is
    // so, which a real range shows in the integration test of the claim.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let unread = "HEAD..HEAD".to_string();
    let claims = [Claim::None, Claim::DepsUnchanged(vec![unread.clone()])];
    for (push, enabled) in [(false, true), (true, false), (false, false)] {
        for claim in &claims {
            assert_eq!(gate(push, enabled, claim, tmp.path()), Gate::Off);
        }
    }
    assert_eq!(gate(true, true, &claims[0], tmp.path()), Gate::Run(None));
    assert_eq!(
        gate(true, true, &claims[1], tmp.path()),
        Gate::Run(Some(Refuted::Unread(unread)))
    );
}

#[test]
fn a_workspace_with_a_member_has_one() {
    // The control. Without it the test above passes on an implementation
    // that answers false for everything, which would skip the gate on every
    // repository rather than on the one that cannot run it.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    write(
        &tmp.path().join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"one\"]\n",
    );
    write(
        &tmp.path().join("one/Cargo.toml"),
        "[package]\nname = \"one\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&tmp.path().join("one/src/lib.rs"), "");
    assert!(matches!(package_graph(tmp.path()), PackageGraph::Present));
}

/// Writes the shared fixture for the two tests below: a `deny.toml` that
/// allows no licence at all, and one real crate carrying `license =
/// "MIT"` (so the violation is "MIT is not on the allow list", not "no
/// licence field", which is what an earlier version of this fixture
/// actually failed on). `member_root` is where the crate's own workspace
/// sits, relative to `root`: `mock/research/p1` for the spike case, `.`
/// for the non-spike control.
fn write_license_denial_fixture(root: &Path, member_root: &str) {
    write(&root.join("deny.toml"), "[licenses]\nallow = []\n");
    let member = root.join(member_root);
    write(
        &member.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"one\"]\n",
    );
    write(
        &member.join("one/Cargo.toml"),
        "[package]\nname = \"one\"\nversion = \"0.0.0\"\nedition = \"2021\"\nlicense = \"MIT\"\n",
    );
    write(&member.join("one/src/lib.rs"), "");
}

/// Runs `cargo deny check licenses` directly against the fixture, rather
/// than through `check()` / `run_deny` (which run every category,
/// including advisories, and can spend real time on a first fetch of the
/// advisory database). Licence checking reads only the crate's own
/// manifest and `deny.toml`, so this needs no network, and the returned
/// output lets a test assert on the specific reason rather than trusting
/// a bare exit code: a network failure elsewhere would not produce this
/// text.
fn license_check_output(member_root: &Path, config: &Path) -> std::process::Output {
    Command::new("cargo")
        .arg("deny")
        .arg("--config")
        .arg(config)
        .arg("check")
        .arg("licenses")
        .current_dir(member_root)
        .output()
        .expect("cargo deny check licenses did not run at all")
}

#[test]
fn a_spike_tree_root_has_a_readable_package_graph() {
    // Needs only `cargo`, not `cargo-deny`: this is the state that made
    // the reported defect possible in the first place, and it holds
    // whether or not cargo-deny is installed to check it end to end.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write_license_denial_fixture(root, "mock/research/p1");
    assert!(matches!(
        package_graph(&root.join("mock/research/p1")),
        PackageGraph::Present
    ));
}

#[test]
#[ignore = "needs cargo-deny"]
fn a_spike_tree_with_a_readable_graph_that_fails_deny_is_still_skipped() {
    require_cargo_deny();
    // The reported defect: `cargo metadata --no-deps` can come back
    // Present (readable) on a spike whose git dependency no longer
    // resolves, because `--no-deps` never walks the dependency it would
    // have failed on. `cargo deny check` does the full resolution and
    // fails there instead, on the same tree the `Unreadable` arm used to
    // be the only one that exempted. `decide_root_action_skips_a_spike_
    // tree_whatever_its_graph_state` covers the same shape purely; this
    // one checks it end to end through `check()`.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write_license_denial_fixture(root, "mock/research/p1");
    let config = root.join("deny.toml");

    // The specific reason `cargo deny check` would fail here, established
    // independently of `check()` and without touching the network: `one`
    // carries `license = "MIT"`, `deny.toml` allows nothing, so the
    // licence check names both. A run that failed instead because the
    // network was unavailable would not print either.
    let licenses = license_check_output(&root.join("mock/research/p1"), &config);
    assert!(
        !licenses.status.success(),
        "the fixture's own crate should fail its licence check"
    );
    let stderr = String::from_utf8_lossy(&licenses.stderr);
    assert!(
        stderr.contains("rejected") && stderr.contains("MIT") && stderr.contains("one"),
        "did not fail for the reason the fixture is built to cause: {stderr}"
    );

    let actions = check(root, true)
        .expect("a spike tree with a readable but deny-failing graph must not block");
    assert!(
        actions
            .iter()
            .any(|a| a.contains("mock/research/p1") && a.contains("spike tree")),
        "did not skip the spike tree once its graph read as present: {actions:?}"
    );
}

#[test]
fn a_non_spike_root_has_a_readable_package_graph() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write_license_denial_fixture(root, ".");
    assert!(matches!(package_graph(root), PackageGraph::Present));
}

#[test]
#[ignore = "needs cargo-deny"]
fn a_non_spike_root_with_a_readable_graph_that_fails_deny_still_blocks() {
    require_cargo_deny();
    // The control for the spike-tree test above. Without it, a version
    // that skipped every readable-but-failing root (not only spike trees)
    // would pass the positive case too.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write_license_denial_fixture(root, ".");
    let config = root.join("deny.toml");

    let licenses = license_check_output(root, &config);
    assert!(
        !licenses.status.success(),
        "the fixture's own crate should fail its licence check"
    );
    let stderr = String::from_utf8_lossy(&licenses.stderr);
    assert!(
        stderr.contains("rejected") && stderr.contains("MIT") && stderr.contains("one"),
        "did not fail for the reason the fixture is built to cause: {stderr}"
    );

    let err = check(root, true)
        .expect_err("a non-spike root failing cargo deny check has to block the push");
    assert!(
        err.contains("cargo deny check failed"),
        "blocked, but named the wrong reason: {err}"
    );
}

#[test]
#[ignore = "needs cargo-deny"]
fn a_real_failure_under_forced_colour_still_carries_its_error_and_its_summary() {
    require_cargo_deny();
    // The failure the filter had under CARGO_TERM_COLOR=always: every header
    // opens with an escape, none matched, and the tail of the stream, all of it
    // warnings, was shown in place of the error. The fixture therefore has to
    // print warnings after the error, so that a filter that matches nothing
    // leaves a tail of warnings and no error: nineteen allowed licences that
    // the one crate never uses, each an unused-allowance warning. The program
    // run is a wrapper that forces colour in the environment and hands every
    // argument on, which is the one thing a stand-in `cargo` printing plain
    // text cannot show.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write_license_denial_fixture(root, ".");
    let unused = [
        "Apache-2.0",
        "BSD-2-Clause",
        "BSD-3-Clause",
        "ISC",
        "Unicode-3.0",
        "Zlib",
        "0BSD",
        "CC0-1.0",
        "MPL-2.0",
        "Unlicense",
        "BSL-1.0",
        "OpenSSL",
        "CDLA-Permissive-2.0",
        "LGPL-3.0-only",
        "GPL-3.0-only",
        "AGPL-3.0-only",
        "EPL-2.0",
        "Python-2.0",
        "BlueOak-1.0.0",
    ];
    let allow = unused
        .iter()
        .map(|id| format!("\"{id}\""))
        .collect::<Vec<_>>()
        .join(", ");
    write(
        &root.join("deny.toml"),
        &format!("[licenses]\nallow = [{allow}]\n"),
    );
    let wrapper = root.join("coloured-cargo");
    crate::test_exec::write_executable(
        &wrapper,
        b"#!/usr/bin/env bash\nexport CARGO_TERM_COLOR=always\nexec cargo \"$@\"\n",
    );
    let err = run_deny_with(wrapper.as_os_str(), root, &root.join("deny.toml"))
        .expect_err("the fixture's crate fails its licence check");
    assert!(
        err.contains("error[rejected]"),
        "the error is missing:\n{err}"
    );
    assert!(
        err.contains("licenses FAILED"),
        "the summary line, which is on stdout, is missing:\n{err}"
    );
    assert!(
        err.contains("exited with status 4"),
        "the status is missing:\n{err}"
    );
    assert!(
        !err.contains('\u{1b}'),
        "colour reached the failure:\n{err}"
    );
    assert!(
        !err.contains("warning["),
        "a warning reached the failure of a check that had an error:\n{err}"
    );
}
