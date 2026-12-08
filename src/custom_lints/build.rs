//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Building the generated crate into a cdylib, the same way wherever it runs.
//!
//! **The build is hermetic against the environment.** What a build reads from the process
//! environment (`RUSTFLAGS`, `CARGO_PROFILE_*`, `RUSTC_WRAPPER`, `CARGO_BUILD_*` and the rest of
//! cargo's `CARGO_*` configuration) would change the library the way an edit does, and no identity
//! could list them all. So the child gets only [`KEPT_ENV`] and [`KEPT_ENV_PREFIXES`], which place
//! cargo (where the toolchain and the registry are, the network, the terminal), and the release
//! profile is pinned on the command line, where it outranks every config file. What cargo reads
//! from config files is the one input left, and `identity` folds those files in.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

/// Variables the build is given as they are: where the toolchain, the registry and the target
/// directory are, how to reach the network, and how the terminal renders.
const KEPT_ENV: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "TMPDIR",
    "LANG",
    "LC_ALL",
    "TERM",
    "NO_COLOR",
    "CLICOLOR",
    "CLICOLOR_FORCE",
    "CARGO_HOME",
    "CARGO_TARGET_DIR",
    "CARGO_BUILD_TARGET_DIR",
    "CARGO_BUILD_JOBS",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "SSH_AUTH_SOCK",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "CURL_CA_BUNDLE",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
    "GIT_SSH",
    "GIT_SSH_COMMAND",
    "GIT_ASKPASS",
    "GIT_TERMINAL_PROMPT",
];

/// Families of the same kind, by prefix. `GIT_DIR` and its kin are not among them: a commit hook
/// sets those for the repository being committed to, and a fetch must not follow them.
const KEPT_ENV_PREFIXES: &[&str] =
    &["CARGO_NET_", "CARGO_HTTP_", "CARGO_REGISTRIES_", "CARGO_REGISTRY_", "CARGO_TERM_", "GIT_CONFIG_", "GIT_SSL_"];

/// The release profile as the identity names it, pinned with `--config` so no file or variable
/// moves it.
const PINNED_PROFILE: &[&str] = &[
    "profile.release.opt-level=3",
    "profile.release.debug=false",
    "profile.release.debug-assertions=false",
    "profile.release.overflow-checks=false",
    "profile.release.lto=false",
    "profile.release.panic=\"unwind\"",
    "profile.release.codegen-units=16",
    "profile.release.incremental=false",
    "profile.release.strip=\"none\"",
    "profile.release.rpath=false",
    "build.rustflags=[]",
];

/// Whether the build is given the variable `name`.
pub(crate) fn keeps_env(name: &str) -> bool {
    KEPT_ENV.contains(&name) || KEPT_ENV_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// Whether `name` is a variable of git's that the build keeps for a fetch: the caller's way of
/// reaching a remote (ssh, a password prompt, configuration and certificates), which git does not
/// set for a hook. Every other variable that begins `GIT_` names the repository being committed or
/// pushed to, or the commit itself, and a command the engine starts for another tree drops it.
pub(crate) fn is_a_git_connection_variable(name: &str) -> bool {
    name.starts_with("GIT_") && keeps_env(name)
}

/// How many of cargo's last lines a failed build carries in its report.
const TAIL_LINES: usize = 8;

/// The last line of a failed build's report where cargo printed `E0308` between two `LintPack`
/// types, which is two copies of `mockspace-lint-rules` in one graph. The blocking message reads it
/// back, so it lists that cause only where cargo showed it.
pub(crate) const TWO_COPIES_FOUND: &str = "cargo printed `E0308` between two `LintPack` types";

/// What cargo wrote to stderr that a failed build reports: its last lines, and whether it printed
/// the type mismatch that two copies of the lint rules make.
#[derive(Default)]
pub(crate) struct StderrDigest {
    tail:     VecDeque<String>,
    mismatch: bool,
    lint_pack: bool,
}

impl StderrDigest {
    /// Take one line cargo wrote, with its terminal escapes taken out. A blank line is not kept.
    pub(crate) fn feed(&mut self, line: &str) {
        let line = without_escapes(line);
        let line = line.trim_end();
        if line.trim().is_empty() {
            return;
        }
        self.mismatch |= line.contains("error[E0308]");
        self.lint_pack |= line.contains("LintPack");
        if self.tail.len() == TAIL_LINES {
            self.tail.pop_front();
        }
        self.tail.push_back(line.to_string());
    }

    /// The report of a failed build: the last lines cargo wrote, then [`TWO_COPIES_FOUND`] where
    /// cargo printed it.
    pub(crate) fn report(&self) -> String {
        let mut out = String::from(
            "building the custom-lint cdylib failed; the last lines cargo wrote:",
        );
        for line in &self.tail {
            out.push_str("\n  ");
            out.push_str(line);
        }
        if self.mismatch && self.lint_pack {
            out.push('\n');
            out.push_str(TWO_COPIES_FOUND);
        }
        out
    }
}

/// What a unit is to the build: a library, a procedural macro or a build script. The last two run
/// while building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnitKind {
    Lib,
    ProcMacro,
    BuildScript,
}

/// One unit cargo reported: the files it made, whether it reused them, what it is and whether its
/// package is a path of the tree. A build script or procedural macro of a path package runs code
/// whose reads no dep-info lists, unless `macro_purity` shows a macro to read nothing of the kind.
pub(crate) struct Unit {
    pub files:    Vec<PathBuf>,
    pub fresh:    bool,
    pub kind:     UnitKind,
    pub in_tree:  bool,
    /// The manifest of the unit's package, which is how the package is found in cargo metadata.
    pub manifest: PathBuf,
}

impl Unit {
    /// Code of the tree that runs while building.
    pub(crate) fn runs_in_tree(&self) -> bool {
        self.in_tree && self.kind != UnitKind::Lib
    }
}

/// What a build made, and when it began.
pub(crate) struct Built {
    pub dylib:   PathBuf,
    /// The moment before cargo was started. A source modified after it may or may not have been
    /// read by the compiler, so a library built beside such a source is not kept.
    pub started: SystemTime,
    /// Every unit cargo reported, the library's dependencies among them.
    pub units:   Vec<Unit>,
    /// Whether cargo reused an earlier output instead of building, as its own report says.
    pub fresh:   bool,
}

/// `cargo build` the cdylib and return the built library path.
///
/// **The path comes from cargo, not from a directory listing.** Two reasons,
/// and the second is the one that bit:
///
///   - cargo honours `CARGO_TARGET_DIR`, which is set on any machine sharing
///     one build dir across worktrees, so the artifact need not be under
///     `gen_dir` and a listing there finds nothing;
///   - worse, where a previous run left a file in the expected place, that
///     stale copy loads and the engine answers from an old build of the
///     project's lints and tools, silently. Reads exactly like an edit not
///     taking effect, and cost two rounds chasing a phantom loader bug.
///
/// Pinning `--target-dir` fixes both and forecloses the cache: every fresh
/// clone, worktree and fixture then pays a cold release build of the whole dep
/// graph, which is what saturated a laptop. Taking the path out of
/// `--message-format json` fixes both and keeps the cache, because the path
/// comes from the run that produced it and cannot be a leftover.
pub(crate) fn build_cdylib(
    gen_dir: &Path,
    crate_name: &str,
    remaps: &[(PathBuf, String)],
) -> Result<Built, String> {
    let started = SystemTime::now();
    // json-render-diagnostics puts artifacts on stdout and still renders
    // warnings and errors to stderr the way a human expects.
    let mut command = Command::new("cargo");
    command.arg("rustc").arg("--release").arg("--lib");
    for setting in PINNED_PROFILE {
        command.arg("--config").arg(setting);
    }
    command
        .arg("--manifest-path")
        .arg(gen_dir.join("Cargo.toml"))
        .arg("--message-format")
        .arg("json-render-diagnostics");
    // Piped, cargo would drop its colour and progress for a terminal that is
    // there all the same, so it is asked for where the relay writes to one.
    command.args(colour_args(std::io::stderr().is_terminal()));
    // Only the generated crate gets these, so the dependencies stay shared between trees.
    // FIXME(3f67a1d5a1d0): a tool's or path package's own `file!()`, and the path a procedural macro of the
    // tree gets from `proc_macro2::Span::local_file()`, still name the tree, since the remap stops at
    // the generated crate. Options on the ticket include cargo's `trim-paths`
    // (nightly, needs vetting).
    if !remaps.is_empty() {
        command.arg("--");
        for (from, to) in remaps {
            command.arg(format!("--remap-path-prefix={}={to}", from.display()));
        }
    }
    command
        .env_clear()
        .envs(std::env::vars_os().filter(|(k, _)| k.to_str().is_some_and(keeps_env)))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|e| format!("could not run cargo build for the lint cdylib: {e}"))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "cargo build gave no stdout to read artifacts from".to_string())?;
    // A build script of a dependency speaks to whoever builds that dependency
    // as their own: here it is a library of the lint crate, so its warnings say
    // nothing the committer can act on, and they are not passed on. Everything
    // else cargo writes to stderr is, as it comes.
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "cargo build gave no stderr to pass on".to_string())?;
    let own = crate_name.to_string();
    let relay = std::thread::spawn(move || {
        let mut digest = StderrDigest::default();
        let _ = relay_stderr(stderr, &mut std::io::stderr().lock(), &own, &mut digest);
        digest
    });
    let mut found = None;
    let mut fresh = false;
    let mut units: Vec<Unit> = Vec::new();
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        units.extend(artifact_unit(&line));
        if let Some(p) = cdylib_artifact(&line, crate_name) {
            found = Some(p);
            fresh = artifact_is_fresh(&line);
        }
    }

    // NOTE: stdout drained first, else a full pipe deadlocks the wait
    let status = child
        .wait()
        .map_err(|e| format!("could not wait on cargo build for the lint cdylib: {e}"))?;
    let digest = relay.join().unwrap_or_default();
    if !status.success() {
        return Err(digest.report());
    }

    let dylib = found.ok_or_else(|| {
        format!(
            "cargo reported success but emitted no cdylib artifact for \
             `{crate_name}`, so the build produced nothing this engine can load"
        )
    })?;
    // NOTE: the path is known now, so the tree cargo actually wrote is known
    // too, and that is the one worth keeping out of the desktop index. Under
    // CARGO_TARGET_DIR it is nowhere this engine computed, so marking
    // `<mock>/target` marks an almost-empty directory and leaves the large one
    // indexed. Only reachable here because the path came from cargo.
    crate::build_dir::mark_target_root_of(&dylib);
    Ok(Built { dylib, started, units, fresh })
}

/// Whether a `compiler-artifact` line says cargo reused the output.
fn artifact_is_fresh(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|m| m.get("fresh").and_then(|f| f.as_bool()))
        .unwrap_or(false)
}

/// The unit a `compiler-artifact` line of cargo's json reports, whatever it is.
///
/// A package id of a path package carries `path+` in both spellings cargo has used.
fn artifact_unit(line: &str) -> Option<Unit> {
    let msg: serde_json::Value = serde_json::from_str(line).ok()?;
    if msg.get("reason")?.as_str()? != "compiler-artifact" {
        return None;
    }
    let files = msg
        .get("filenames")?
        .as_array()?
        .iter()
        .filter_map(|f| f.as_str().map(PathBuf::from))
        .collect();
    let has = |name: &str| {
        msg.get("target")
            .and_then(|t| t.get("kind"))
            .and_then(|k| k.as_array())
            .is_some_and(|kinds| kinds.iter().any(|k| k == name))
    };
    let kind = if has("proc-macro") {
        UnitKind::ProcMacro
    } else if has("custom-build") {
        UnitKind::BuildScript
    } else {
        UnitKind::Lib
    };
    let in_tree = msg.get("package_id").and_then(|p| p.as_str()).is_some_and(|p| p.contains("path+"));
    let manifest = msg.get("manifest_path").and_then(|m| m.as_str()).map(PathBuf::from).unwrap_or_default();
    Some(Unit {
        files,
        fresh: msg.get("fresh").and_then(|f| f.as_bool()).unwrap_or(false),
        kind,
        in_tree,
        manifest,
    })
}

/// One line of cargo's json, to the cdylib path it names, or nothing.
///
/// NOTE: cargo normalises a lib target's name, so the package
/// `mockspace-lints-<hash>` arrives here as `mockspace_lints_<hash>`. matching
/// on the package name finds nothing at all, silently, which is why the
/// substitution is done rather than assumed.
pub(crate) fn cdylib_artifact(line: &str, crate_name: &str) -> Option<PathBuf> {
    let msg: serde_json::Value = serde_json::from_str(line).ok()?;
    if msg.get("reason")? != "compiler-artifact" {
        return None;
    }
    let target = msg.get("target")?;
    if target.get("name")? != crate_name.replace('-', "_").as_str() {
        return None;
    }
    if !target
        .get("kind")?
        .as_array()?
        .iter()
        .any(|k| k == "cdylib")
    {
        return None;
    }
    // one target can emit several files; take the loadable one
    msg.get("filenames")?
        .as_array()?
        .iter()
        .filter_map(|f| f.as_str())
        .map(PathBuf::from)
        .find(|p| {
            p.extension()
                .is_some_and(|e| e == "dylib" || e == "so" || e == "dll")
        })
}

/// Pass cargo's stderr on line by line, byte for byte, holding back only a
/// dependency's build script warning. A line that is not UTF-8 cannot be one
/// and passes unchanged; reading by text stopped at the first such line, and
/// the pipe closing under cargo then failed its writes. What it passes on is also fed to
/// `digest`, which is what a failed build reports; the lines it holds back are not.
fn relay_stderr(
    from: impl std::io::Read,
    to: &mut impl std::io::Write,
    own: &str,
    digest: &mut StderrDigest,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(from);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        let text = std::str::from_utf8(&line).ok().map(|t| t.trim_end_matches(['\n', '\r']));
        if text.is_some_and(|t| is_dependency_build_script_warning(t, own)) {
            continue;
        }
        to.write_all(&line)?;
        if let Some(text) = text {
            digest.feed(text);
        }
    }
}

/// The colour flag cargo is given: `always` where its stderr reaches a
/// terminal through the relay, and cargo's own default otherwise.
fn colour_args(terminal: bool) -> Vec<&'static str> {
    if terminal { vec!["--color", "always"] } else { Vec::new() }
}

/// `line` with its terminal escape sequences (`ESC [ ... <letter>`) taken out,
/// so a coloured line is read as the text it shows.
fn without_escapes(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.next() == Some('[') {
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// Whether a line of cargo's stderr is a `cargo::warning` from the build
/// script of a package other than the lint crate itself: cargo writes those as
/// `warning: <package>@<version>: <text>`, coloured on a terminal. `own` is
/// the generated lint crate's package name, compared whole, `-` and `_` alike,
/// so a dependency whose name is a prefix of it is still a dependency.
fn is_dependency_build_script_warning(line: &str, own: &str) -> bool {
    let line = without_escapes(line);
    let Some((unit, _)) = line.strip_prefix("warning: ").and_then(|rest| rest.split_once(": ")) else {
        return false;
    };
    let Some((package, version)) = unit.split_once('@') else {
        return false;
    };
    let named = !package.is_empty()
        && package.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    let versioned = version.starts_with(|c: char| c.is_ascii_digit());
    named && versioned && own.replace('-', "_") != package.replace('-', "_")
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
