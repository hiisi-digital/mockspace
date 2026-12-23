//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Best-effort `cargo-deny` gate for pre-push.
//!
//! Runs `cargo deny check` in each workspace root the repo contains, each
//! pointing at the repo's single `deny.toml` via `--config`, so one config
//! governs every root (including a nested `mock/` workspace and any excluded
//! sub-workspace). This is what catches license-incompatible or advisory-flagged
//! transitive dependencies across the whole graph, not only the root workspace's.
//!
//! Blocks the push when cargo-deny reports a violation in some workspace root.
//! Skipped (never blocking), each with its own reason: no `deny.toml` at the
//! repo root; cargo-deny not installed; a workspace root whose relative path
//! carries a whole `research` path component (a spike tree, which also covers
//! `mock/research/sketches/**`), whatever `cargo metadata` or `cargo deny`
//! itself say about it; or a root whose `cargo metadata` resolves to an empty
//! package list. A non-spike root whose package graph cannot be read at all
//! blocks rather than being skipped: `cargo metadata` failing outright says
//! nothing about whether the manifest is clean. Opt out with
//! `deny_check = false` in `mockspace.toml`.
//!
//! A pass shows one line per root and none of what cargo-deny printed; a failure
//! shows only its errors, its summary line and its exit status
//! ([`failure_text`]). The gate also stands down for a push whose
//! `--deps-unchanged` is so ([`claim`], [`gate`]).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) mod claim;
use claim::{Claim, Refuted};

/// What a blocked deny gate's message opens with when cargo-deny reported a violation.
pub(crate) const FAILED_PREFIX: &str = "cargo deny check failed";

/// What a blocked deny gate's message opens with when a root's package graph could not be read.
pub(crate) const UNREAD_PREFIX: &str = "deny_check:";

/// Whether `message` is one this gate blocks with.
pub(crate) fn is_block_message(message: &str) -> bool {
    message.starts_with(FAILED_PREFIX) || message.starts_with(UNREAD_PREFIX)
}

/// Run the deny gate. `Err(message)` on either of two things: cargo-deny
/// reporting a violation in some workspace root, or a non-spike root whose
/// package graph could not be read at all (the pre-push gate blocks on both).
/// `Ok(actions)` otherwise, including every skip path, with the action lines
/// for the caller to log:
///
/// - the repo has no `deny.toml` (nothing to run against);
/// - cargo-deny is not installed;
/// - a workspace root is a spike tree, per [`is_a_spike_tree`];
/// - a workspace root's package graph resolved to no packages at all
///   (`PackageGraph::Empty`);
/// - a workspace root's `cargo deny check` passed cleanly.
pub fn check(repo_root: &Path, enabled: bool) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();
    if !enabled {
        return Ok(actions);
    }
    let config = repo_root.join("deny.toml");
    if !config.is_file() {
        return Ok(actions);
    }
    // Absolute config path so `--config` stays valid under the per-root
    // `current_dir` we set for each `cargo deny` invocation. `is_file`
    // passed, so canonicalize resolves; keep the joined path if it somehow
    // does not (a relative repo_root would then be the footgun, not this).
    let config = config.canonicalize().unwrap_or(config);
    if !cargo_deny_installed() {
        actions.push(
            "deny_check: skipped, cargo-deny not installed (cargo install cargo-deny)".to_string(),
        );
        return Ok(actions);
    }

    for root in workspace_roots(repo_root) {
        let where_ = rel(repo_root, &root);
        let spike = is_a_spike_tree(&under(repo_root, &root));
        // Spike roots are decided before any cargo call is made for them: a
        // probe or a sketch takes shortcuts everywhere and nothing it depends
        // on reaches a consumer, so nothing `cargo metadata` or `cargo deny`
        // could say about its graph changes the answer. `decide_root_action`
        // still takes a `PackageGraph`, for a caller that has one; this one
        // is a placeholder the function never inspects once `spike` is true,
        // which is what the exhaustive unit tests below establish.
        let graph = if spike {
            PackageGraph::Present
        } else {
            // A workspace with no packages has no dependency graph, so
            // cargo-deny exits non-zero on `cargo metadata` before it looks
            // at a single licence. Reading that as a violation blocks a push
            // over a repository layout somebody chose on purpose, and says
            // the wrong thing about why; `decide_root_action` treats it as
            // its own skip rather than folding it into `Unreadable`.
            package_graph(&root)
        };
        match decide_root_action(spike, graph) {
            RootAction::Skip(SkipReason::SpikeTree) => {
                actions.push(format!("deny_check: skipped, {where_} is a spike tree"));
            },
            RootAction::Skip(SkipReason::EmptyGraph) => {
                actions.push(format!(
                    "deny_check: skipped, no package graph to check ({where_})"
                ));
            },
            RootAction::Block => {
                return Err(format!(
                    "{UNREAD_PREFIX} could not read the package graph in {where_}, so nothing was checked"
                ));
            },
            RootAction::RunDeny => {
                match run_deny(&root, &config) {
                    Ok(()) => {
                        actions.push(format!("deny_check: cargo deny check passed ({where_})"));
                    },
                    Err(why) => {
                        return Err(format!(
                            "{FAILED_PREFIX} in {where_} (license/advisory/ban/source violation)\n{why}"
                        ));
                    },
                }
            },
        }
    }
    Ok(actions)
}

/// What to do with one workspace root, given whether it is a spike tree and
/// what `cargo metadata` said about its package graph. Pure: no process is
/// spawned here, which is what lets every branch be unit-tested without
/// `cargo` or `cargo-deny` installed.
///
/// `spike` decides the outcome outright, regardless of `graph`: a spike root
/// is always [`SkipReason::SpikeTree`], whatever state its graph is in.
/// `check()` relies on that to skip calling `cargo metadata` for a spike root
/// at all, by never computing a real `graph` for one; the tests below drive
/// every `PackageGraph` variant through `spike = true` to establish the same
/// thing from the pure side.
#[derive(Debug, PartialEq, Eq)]
enum RootAction {
    /// Never blocks. Carries the reason for the caller's action line.
    Skip(SkipReason),
    /// The graph could not be read and the root is not a spike tree: blocks.
    Block,
    /// Neither a skip nor a block: run `cargo deny check` and act on it.
    RunDeny,
}

#[derive(Debug, PartialEq, Eq)]
enum SkipReason {
    /// The root sits inside the audit trail, per [`is_a_spike_tree`].
    SpikeTree,
    /// `cargo metadata` resolved to no packages at all.
    EmptyGraph,
}

fn decide_root_action(spike: bool, graph: PackageGraph) -> RootAction {
    if spike {
        return RootAction::Skip(SkipReason::SpikeTree);
    }
    match graph {
        PackageGraph::Empty => RootAction::Skip(SkipReason::EmptyGraph),
        PackageGraph::Unreadable => RootAction::Block,
        PackageGraph::Present => RootAction::RunDeny,
    }
}

/// Whether a root sits inside the audit trail rather than the shipped tree.
///
/// Matches exactly one thing: a whole `research` path component, so a crate
/// named `research-tools` is not caught by a crate named `research`. That is
/// the workspace's own reserved name for a panel's probes, `mock/research/**`,
/// and it is also what a feasibility sketch lives under here: a sketch is
/// `mock/research/sketches/**`, a `research` component away from anywhere
/// else, so a bare `sketches` component with no `research` above it, such as
/// `tools/sketches/x`, is not a spike tree and blocks like any other root.
/// Matching `sketches` on its own used to be part of this, back when the
/// spike exemption fired only where `cargo metadata` had already failed; now
/// that it is unconditional, a name that wide would skip a legitimately
/// shipped `sketches` crate outside `research/`.
///
/// A first-party crate that genuinely lives under a `research` component
/// would be skipped rather than blocked, whatever `cargo metadata` or `cargo
/// deny` itself say about it. That is the wrong answer in principle and a
/// tolerable one in practice, because the action line names the root it
/// skipped and why, so the skip is readable rather than silent.
///
/// Takes a path rather than the rendered message string, so what counts as a
/// component is the platform's answer and not whichever separator `display`
/// happened to use.
fn is_a_spike_tree(rel_path: &Path) -> bool {
    rel_path.components().any(|c| c.as_os_str() == "research")
}

/// The part of `path` below `repo_root`, for deciding things about where a root
/// sits. Falls back to `.`, which is not a spike tree, so a path that somehow
/// does not sit under the repo blocks rather than being skipped on the strength
/// of a component from somewhere above the repository.
fn under(repo_root: &Path, path: &Path) -> PathBuf {
    path.strip_prefix(repo_root)
        .map(Path::to_path_buf)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// What `cargo metadata` says about the packages at one workspace root.
///
/// Three states, and the third is why this is not a bool. A graph that cannot
/// be read is not an absent graph: skipping on it would let a repository whose
/// manifest is broken push with nothing checked, and log that there was nothing
/// to check.
enum PackageGraph {
    /// Packages resolved. cargo-deny has something to analyse.
    Present,
    /// Resolved to nothing. A virtual manifest with no members is the shape:
    /// a repository whose crates each carry their own `[workspace]`, so none of
    /// them reaches a consumer's dependency graph, has exactly this at the top.
    Empty,
    /// cargo could not be run, exited non-zero, or answered with something this
    /// cannot read. Nothing is known either way.
    Unreadable,
}

fn package_graph(root: &Path) -> PackageGraph {
    // The exit code alone is not the signal: `cargo metadata` succeeds on an
    // empty workspace and reports an empty `packages` array. cargo-deny is the
    // one that then exits non-zero, saying the manifest contains no package.
    let Ok(out) = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .stderr(std::process::Stdio::null())
        .output()
    else {
        return PackageGraph::Unreadable;
    };
    if !out.status.success() {
        return PackageGraph::Unreadable;
    }
    match serde_json::from_slice::<serde_json::Value>(&out.stdout)
        .ok()
        .and_then(|v| v.get("packages").and_then(|p| p.as_array()).map(Vec::len))
    {
        Some(0) => PackageGraph::Empty,
        Some(_) => PackageGraph::Present,
        None => PackageGraph::Unreadable,
    }
}

/// Whether the `cargo-deny` subcommand is available.
fn cargo_deny_installed() -> bool {
    Command::new("cargo")
        .args(["deny", "--version"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Run `cargo deny --color never --config <config> check` in `root`. `Ok` on a
/// clean check, and silent: a pass hands back nothing of what cargo-deny
/// printed, which on a graph with a few hundred crates is every duplicate, every
/// unused allowance and every inclusion graph it knows. `Err` carries what
/// explains a failure, per [`failure_text`].
fn run_deny(root: &Path, config: &Path) -> Result<(), String> {
    run_deny_with(OsStr::new("cargo"), root, config)
}

/// [`run_deny`] with the program named, which is what lets a test stand in for
/// `cargo` and print whatever it likes. `--color never` is what keeps the
/// headers [`failure_text`] reads plain text whatever `CARGO_TERM_COLOR` says,
/// and both streams are captured, since cargo-deny writes its diagnostics to
/// stderr and its closing summary line to stdout.
fn run_deny_with(program: &OsStr, root: &Path, config: &Path) -> Result<(), String> {
    // `cargo deny check` writes a `Cargo.lock` beside a manifest that has none, and a root
    // whose lockfile is not committed then holds an untracked file after every push. A lockfile
    // the check made is removed with the check, on a pass and on a failure alike; one that stood
    // is left as the check left it.
    let lock = root.join("Cargo.lock");
    let stood = lock.symlink_metadata().is_ok();
    let out = Command::new(program)
        .arg("deny")
        .arg("--color")
        .arg("never")
        .arg("--config")
        .arg(config)
        .arg("check")
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .output();
    if !stood {
        let _ = std::fs::remove_file(&lock);
    }
    let out = out.map_err(|e| format!("could not run `cargo deny`: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    Err(failure_text(
        &String::from_utf8_lossy(&out.stderr),
        &String::from_utf8_lossy(&out.stdout),
        out.status.code(),
    ))
}

/// How many trailing lines of the stream a failure with no `error` diagnostic in
/// it keeps.
const FAILURE_TAIL_LINES: usize = 40;

/// What of cargo-deny's output explains a failed check: from `stderr`, the
/// blocks that open with an `error` header, up to the next header of any
/// severity; from `stdout`, the closing `advisories ... sources ...` summary
/// line; and the exit status, which tells a failed check (4) from a configuration
/// cargo-deny could not read (1). The warnings are what fill the stream on a
/// passing run too and say nothing about why this one failed. A failure with no
/// `error` block in it, cargo-deny dying on something that is not a diagnostic,
/// keeps the last [`FAILURE_TAIL_LINES`] lines of `stderr` instead, since keeping
/// nothing would make it a failure that says nothing.
fn failure_text(stderr: &str, stdout: &str, code: Option<i32>) -> String {
    let mut kept = String::new();
    let mut keep = false;
    for line in stderr.lines() {
        if let Some(error) = diagnostic_header(line) {
            keep = error;
        }
        if keep {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    if kept.is_empty() {
        let lines: Vec<&str> = stderr.lines().collect();
        let from = lines.len().saturating_sub(FAILURE_TAIL_LINES);
        for line in &lines[from ..] {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    for line in stdout.lines().filter(|l| l.starts_with("advisories ")) {
        kept.push_str(line);
        kept.push('\n');
    }
    match code {
        Some(code) => kept.push_str(&format!("cargo deny exited with status {code}\n")),
        None => kept.push_str("cargo deny was ended by a signal\n"),
    }
    kept
}

/// Whether `line` opens a rendered diagnostic, and if it does whether that one
/// is an error. A header is flush left and reads `error[code]:`, `warning:`,
/// `note[code]:` or `help:`; the lines under it are indented or blank.
fn diagnostic_header(line: &str) -> Option<bool> {
    for severity in ["error", "warning", "note", "help"] {
        let Some(rest) = line.strip_prefix(severity) else {
            continue;
        };
        if rest.starts_with(':') || rest.starts_with('[') {
            return Some(severity == "error");
        }
    }
    None
}

/// Whether the pre-push dependency gate runs on this invocation.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Gate {
    /// Not a push, or `deny_check = false`: nothing to say about it.
    Off,
    /// Run it, and say why a claim was not taken where one was made.
    Run(Option<Refuted>),
    /// The claim is so: no range it names changes what cargo-deny reads from the
    /// repository. What it reads from outside it, the advisory database and the
    /// yank state of a crate, moves with no push at all and is only seen by a push
    /// that runs the gate.
    StandDown,
}

/// Which of the three this invocation is. `push` is whether the run is the
/// pre-push one, `enabled` is `deny_check` from the config, and `claim` is what
/// the caller says of the dependency inputs, which is checked in `repo_root`.
pub(crate) fn gate(push: bool, enabled: bool, claim: &Claim, repo_root: &Path) -> Gate {
    if !push || !enabled {
        return Gate::Off;
    }
    match claim {
        Claim::None => Gate::Run(None),
        Claim::DepsUnchanged(ranges) => {
            match claim::refuted(ranges, repo_root) {
                None => Gate::StandDown,
                why => Gate::Run(why),
            }
        },
    }
}

/// Whether the repository has a `deny.toml` for the gate to run against, which is
/// what makes saying it stood down worth a line.
pub(crate) fn has_config(repo_root: &Path) -> bool {
    repo_root.join("deny.toml").is_file()
}

/// Every workspace root under `repo_root`: directories whose `Cargo.toml`
/// declares a `[workspace]` table. cargo-deny operates per workspace lockfile,
/// so each is checked independently against the shared config.
fn workspace_roots(repo_root: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    collect_workspace_roots(repo_root, 0, &mut roots);
    roots
}

/// Recursive helper for [`workspace_roots`], bounded in depth and skipping build
/// output and vcs/vendor directories that never hold a first-party workspace.
fn collect_workspace_roots(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 8 {
        return;
    }
    if is_workspace_manifest(&dir.join("Cargo.toml")) {
        out.push(dir.to_path_buf());
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        // `file_type` reads the dir entry directly and does NOT follow
        // symlinks, so a symlinked directory reports `is_dir() == false`
        // and is skipped: no symlink traversal, no cycle exposure.
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let path = entry.path();
        let skip = matches!(
            path.file_name().and_then(|n| n.to_str()),
            Some("target" | ".git" | "node_modules" | ".cargo")
        );
        if !skip {
            collect_workspace_roots(&path, depth + 1, out);
        }
    }
}

/// Whether a `Cargo.toml` at `manifest` declares a `[workspace]` table.
fn is_workspace_manifest(manifest: &Path) -> bool {
    std::fs::read_to_string(manifest)
        .map(|s| s.lines().any(|l| l.trim_start().starts_with("[workspace]")))
        .unwrap_or(false)
}

/// Display `path` relative to `repo_root`, `.` for the root itself.
fn rel(repo_root: &Path, path: &Path) -> String {
    path.strip_prefix(repo_root)
        .ok()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| ".".to_string())
}

#[cfg(test)]
#[path = "deny_lock_tests.rs"]
mod lock_tests;

#[cfg(test)]
#[path = "deny_tests.rs"]
mod tests;
