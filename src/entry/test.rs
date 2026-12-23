//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock test`: run the tests of every tree mockspace owns.
//!
//! **The problem is wider than benches and was solved only for benches.**
//! Everything mockspace compiles that is not a member of the consumer's mock
//! workspace is invisible to `cargo test` run there, and mockspace compiles
//! three such trees: the bench crates, the tool crates, and the generated lint
//! cdylib. A `cargo test` in `mock/` reaches the members and nothing else, so a
//! repository whose `members` list is empty runs no tests at all while
//! appearing to.
//!
//! `mock bench test` closed one third of that. The consequence of leaving the
//! other two open is not abstract: a consumer repository with six tools and
//! four lints had nowhere to put a test for any of them, and grew a directory
//! of loose scripts in another language instead, outside the workspace, run by
//! whoever remembered it existed.
//!
//! So this runs all four, reports them separately, and fails if any fails.
//!
//! **The verb ends with one of four codes**, which the readiness report reads and nothing else
//! does by message: 0 when every tree passed or stands, 1 when a tree failed its tests, 3 when
//! there is no tree to test and 4 when it could not run at all. `--read-only` runs and selects as
//! the verb does and writes no record another run selects by; what failed goes to
//! `crate::suite::read_only`'s file under the target directory.
//!
//! **The benches tree is selected like the members.** Compiling every arm is the
//! one expensive step here, so [`test_benches`] runs it only when its inputs
//! moved since it last passed, or when asked, with `--benches` or with
//! `--full` or `--no-cache` as for the members, and never for a `-p` that names
//! other crates unless `--benches` is given too.
//!
//! **The lint tree is the one that needed no new mechanism.** The generated
//! cdylib already `#[path]`-includes every `mock/lints/*.rs`, so a
//! `#[cfg(test)] mod tests` in a lint file compiles into it and `cargo test`
//! in the generated directory runs it. What was missing was anything that ran
//! that command.
//!
//! **What made the trees reachable also made them expensive.** The empty
//! `[workspace]` table each tool crate carries is what keeps a cdylib out of
//! the consumer's dependency graph, and it is equally what makes the crate its
//! own cargo root: its `target/` sits beside its own manifest and is shared
//! with nothing. So every tool in a repository compiles that repository's
//! dependency set again and keeps its own copy, on every run, and the lint
//! crate taking those tools as path dependencies pays for one more. One shared
//! `--target-dir` for the roots collapses that, and `mock bench test` had
//! already done it for the bench arms.
//!
//! The counts differ per repository and move whenever a tool is added, so they
//! are not written here. `mock tools` reports what a given tree holds.
//!
//! **The members are where the time goes, and they run under `crate::suite`.**
//! A repository whose suites start a GPU device per test spent most of a
//! landing rerunning tests nothing had touched, all of them at once on four
//! cores. Where cargo-nextest is installed the members run only where
//! something they depend on changed, the slow tests a few at a time and
//! skipped where their last pass stands; that module says how each part is
//! inferred. Without nextest, or with `--plain`, the members run under
//! `cargo test` here as they always did.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::build_dir::{build_target_dir, may_pass_target_dir as may_share};
use crate::config::Config;
use crate::entry::cargo_gate::workspace::{self, Located};
use crate::entry::{test_benches, test_lints, test_route};
use crate::suite::{exit, mutants};

/// One tree, its label, and where its manifest lives.
struct Tree {
    what:     &'static str,
    dir:      PathBuf,
    /// Why this tree is not reached by a plain `cargo test` in `mock/`, so a
    /// reader of the output knows what each row is for.
    because:  &'static str,
    /// Whether this tree's own manifest declares `[workspace]`, which is what
    /// makes it a cargo root and the reason it needs [`shared_target_dir`]:
    /// its default `target/` sits next to that manifest and is shared with
    /// nothing.
    ///
    /// Not the same property as being outside a plain `cargo test`. A crate
    /// under `tools/` that the workspace lists in `members` is also outside
    /// nothing, and is not a root either: its default is already `mock/target/`
    /// and redirecting it opens a second build tree rather than closing one.
    own_root: bool,
    /// Whether this is the workspace's own members, which run under
    /// `crate::suite` when nextest is there.
    members:  bool,
    /// The members this run names with `-p`, for a workspace whose manifest is above the
    /// mock directory: a bare `cargo test` there runs the root package where the manifest is
    /// also one, and every member outside `mock/` where it lists any. Empty names none.
    packages: Vec<String>,
}

/// The command line as every cargo this builds is given it: what `crate::suite`
/// reads is left out, ahead of a `--` (after it the words are the test
/// binaries'), and a `--debug=<crate,...>` stands as the `-p` of each crate it
/// names, since asking for a crate's symbols chooses it. The words are split by
/// the table of flags, so a word a valued flag takes is that flag's and is kept.
fn cargo_args(args: &[&str]) -> Vec<String> {
    let words: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let mut out = Vec::new();
    for unit in crate::suite::flags::units(&words) {
        let a = unit[0].as_str();
        if a == "--" || unit.len() > 1 {
            out.extend(unit.iter().cloned());
        } else if let Some(list) = a.strip_prefix("--debug=") {
            for n in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                out.push("-p".to_string());
                out.push(n.to_string());
            }
        } else if !crate::suite::args::is_own_flag(a) {
            out.push(a.to_string());
        }
    }
    out
}

/// Run the tests of every tree. `copy` is the copy of the generated lint crate the load of this very
/// run wrote (`custom_lints::copy`), or `None` where it wrote none.
pub fn run(cfg: &Config, copy: Option<&Path>, args: &[&str]) -> ExitCode {
    let inv = crate::suite::args::parse(args);
    if inv.read_only {
        crate::suite::read_only::start(cfg);
    }
    let owned = cargo_args(args);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    let args = args.as_slice();
    // Packages named with `-p` are members; the trees beside them are not
    // what was asked about, and a `-p` passed to them would fail them.
    let members_only = !inv.packages.is_empty();
    let mut trees: Vec<Tree> = Vec::new();

    // The workspace itself, but only when it has a member.
    //
    // A virtual manifest with an empty `members` does not run zero tests, it
    // ERRORS: "the manifest is virtual, and the workspace has no members". So a
    // repository that keeps its crates elsewhere gets a hard failure from the
    // one tree a plain `cargo test` was supposed to cover, and any caller that
    // reports the result honestly reports a failure caused by nothing being
    // there. Skipped with a note instead.
    //
    // The workspace is the one cargo names from the mock directory, within the repository:
    // the mock directory's own manifest, or the root's where the repository keeps its
    // workspace there. Cargo is asked, since what its members and excludes say is cargo's to
    // decide; reading the manifest for it was wrong on real ones.
    if let Some(packages) = members_tree(cfg) {
        trees.push(Tree {
            what: "workspace members",
            dir: cfg.mock_dir.clone(),
            because: "reached by a plain cargo test",
            own_root: false,
            members: true,
            packages,
        });
    }

    // Tool and bench crates sit INSIDE the workspace directory without being
    // members, which cargo refuses outright: "current package believes it's in
    // a workspace when it's not". The generated lint crate already solves this
    // for itself with a leading empty `[workspace]` table, making it its own
    // root, and a tool crate needs the same one line.
    //
    // Reported here as the one-line fix rather than passed through as cargo's
    // message, which suggests adding the crate to `members` and that is the
    // wrong direction: membership would put a cdylib into the consumer's
    // dependency graph.
    let mut orphaned: Vec<PathBuf> = Vec::new();
    for dir in crate_dirs(&cfg.mock_dir.join("tools")) {
        if is_orphaned(&dir, &cfg.mock_dir) {
            orphaned.push(dir);
            continue;
        }
        // Two ways past `is_orphaned` and only one of them is a root. A
        // manifest declaring `[workspace]` is its own; a crate the workspace
        // lists in `members`, or leaves out with `exclude`, is not, and builds where it sits.
        let own_root = declares_its_own_workspace(&dir);
        trees.push(Tree {
            what: "tool",
            dir,
            because: if own_root {
                "compiled as a path dependency of the lint cdylib, never a member"
            } else {
                "a member of the workspace or excluded from it, so it builds where it sits"
            },
            own_root,
            members: false,
            packages: Vec::new(),
        });
    }

    // Benches are NOT walked here. `mock bench test` already runs them, and it
    // does the one thing a directory walk cannot: a freshly `mock bench init`ed
    // tree has no manifest anywhere, because the arm manifests are generated on
    // demand under `target/`. So the walk finds nothing on the canonical layout
    // and reports it as nothing to run, which is the exact failure `bench.rs`
    // records having already fixed once.
    let bench_dir = cfg.mock_dir.join("benches");
    let bench_tree = bench_dir.exists()
        && std::fs::read_dir(&bench_dir)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false);
    // A tree like the others: it runs when asked for or when its inputs moved
    // since it last passed, and a `-p` naming crates is about those crates.
    // A tree whose inputs cannot be listed has no digest, and with no record to
    // equal it runs.
    let verdict = bench_tree.then(|| {
        test_benches::verdict(
            inv.benches_asked(),
            members_only,
            || test_benches::digest(&cfg.repo_root, &cfg.mock_dir, &bench_dir),
            || test_benches::recorded(&cfg.mock_dir),
        )
    });
    let skipped_benches = match verdict {
        Some(test_benches::Verdict::Skip(why)) => Some(why),
        _ => None,
    };
    let has_benches = matches!(verdict, Some(test_benches::Verdict::Run(_)));
    if let Some(test_benches::Verdict::Skip(why)) = verdict {
        println!("\nbenches : not run ({})", why.describe());
    }

    // The copy of the generated lint crate this run's own load wrote, in the hold of the key
    // directory's lock. The shared crate is written by every run of every worktree, so it is never
    // read here; a run that wrote no copy (no lint file, or an engine started without the
    // launcher's dependency) says so and tests its other trees.
    match lints_tree(copy) {
        Some(tree) => trees.push(tree),
        None => eprintln!("{}", test_lints::no_copy_note()),
    }

    if !orphaned.is_empty() {
        eprintln!(
            "\nmock test: {} crate(s) cannot be tested where they sit. Each is inside the\n\
             mock workspace directory and is not a member, which cargo refuses. Add an\n\
             empty `[workspace]` table at the top of each manifest, the way the generated\n\
             lint crate does, and it becomes its own root:\n",
            orphaned.len()
        );
        for d in &orphaned {
            eprintln!("    {}/Cargo.toml", d.display());
        }
        eprintln!();
    }

    if members_only {
        trees.retain(|t| t.members);
    }

    // A members tree whose `--exclude` leaves no member has no `-p` to give. A bare `cargo test`
    // in its place would run the root package of a manifest that is also one, and end green with
    // the members unrun, so the tree is left out and the run says so.
    let before = trees.len();
    trees.retain(|t| {
        !(t.members && every_member_excluded(&t.packages, &inv.packages, &inv.exclude))
    });
    if trees.len() != before {
        eprintln!("mock test: every member was excluded and nothing of the members was run");
    }

    // A word only nextest reads goes to a nextest run and to no `cargo test`, which refuses
    // it. Where no tree of the run is under nextest there is nowhere for it to go, and the run
    // is refused before anything starts.
    let words: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let nextest_words = test_route::nextest_only_words(&inv);
    if !nextest_words.is_empty() {
        let why = if inv.plain {
            Some("`--plain` runs every tree under cargo test")
        } else if !trees.iter().any(|t| t.members) {
            Some("the run has no members tree")
        } else if !crate::suite::nextest::installed(&cfg.mock_dir) {
            Some("cargo-nextest is not installed")
        } else {
            None
        };
        if let Some(why) = why {
            eprintln!(
                "mock test: {} is read only by cargo-nextest, and no tree of this run is under it \
                 ({why}), so nothing was run",
                nextest_words.join(", ")
            );
            return exit::code(exit::COULD_NOT_RUN);
        }
    }

    // Asked for by name, the mutants run whole or not at all: a part of a member's tests can say
    // of none that no test shows it.
    if inv.mutants
        && let Some(why) = mutants::narrowed(&inv)
    {
        eprintln!(
            "mock test: --mutants runs every test of a crate under each of its mutants, and {why}, \
             so nothing was run"
        );
        return exit::code(exit::COULD_NOT_RUN);
    }

    // A benches tree left out because it passed at these inputs is not an empty
    // run: there was something to test and it stands.
    let benches_stand = matches!(
        verdict,
        Some(test_benches::Verdict::Skip(test_benches::Skip::Unchanged))
    );
    if trees.is_empty() && !has_benches && !benches_stand {
        eprintln!(
            "mock test: no tree to test under {}",
            cfg.mock_dir.display()
        );
        return exit::code(exit::NOTHING_TO_TEST);
    }

    let mut failed: Vec<(&'static str, PathBuf)> = Vec::new();
    // A tree the run could not start is not a tree that failed its tests: the verb then ends
    // with the code for a run that could not run.
    let mut could_not_run = false;
    let fail = |failed: &mut Vec<(&'static str, PathBuf)>, what: &'static str, dir: &Path| {
        if inv.read_only {
            crate::suite::read_only::add_tree(cfg, what, dir);
        }
        failed.push((what, dir.to_path_buf()));
    };
    // Counted rather than derived from `trees`, because the benches tree is
    // run below and is deliberately not in it. Reporting `trees.len()` said
    // `7 tree(s) green` on a run that tested eight, and `1 of 0` where the
    // only tree was benches.
    let mut ran = ran_count(trees.len(), has_benches);

    let shared = shared_target_dir(cfg, &trees, args);

    for t in &trees {
        println!("\n=== {} : {} ===", t.what, t.dir.display());
        println!("    ({})", t.because);
        // The members run under nextest, chosen from what changed, when it is
        // installed; `crate::suite` says when it is not and this runs them as
        // it always did.
        if t.members
            && let Some(code) = crate::suite::run(cfg, &inv)
        {
            if code == exit::code(exit::COULD_NOT_RUN) {
                could_not_run = true;
                fail(&mut failed, t.what, &t.dir);
            } else if code != ExitCode::SUCCESS {
                fail(&mut failed, t.what, &t.dir);
            }
            continue;
        }
        // The members' opt levels hold under plain cargo test too.
        let cargo_config = if t.members {
            match crate::suite::plain_cargo_config(cfg, &inv) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("mock test: {e}");
                    could_not_run = true;
                    fail(&mut failed, t.what, &t.dir);
                    continue;
                },
            }
        } else {
            None
        };
        // Under plain cargo the tree is given what cargo reads, and says what it was not.
        let given = test_route::plain(&t.dir, t.members, &words);
        for note in &given.notes {
            println!("    ({note})");
        }
        let given: Vec<&str> = given.words.iter().map(String::as_str).collect();
        let named = with_members_named(&t.packages, &inv.packages, &inv.exclude, &given);
        let named: Vec<&str> = named.iter().map(String::as_str).collect();
        let ended = if t.what == test_lints::WHAT {
            test_lints::run_copy(
                &t.dir,
                redirect_for(t, shared.as_ref()),
                &named,
                &mut std::io::stderr(),
            )
        } else {
            how_it_ran(
                plain_command(
                    &t.dir,
                    redirect_for(t, shared.as_ref()),
                    cargo_config.as_deref(),
                    &named,
                )
                .status(),
                &t.dir,
            )
        };
        match ended {
            Ran::Passed => {
                if t.members {
                    crate::suite::plain_passed(cfg, &inv);
                }
            },
            Ran::Failed => fail(&mut failed, t.what, &t.dir),
            Ran::NotStarted => {
                could_not_run = true;
                fail(&mut failed, t.what, &t.dir);
            },
        }
    }

    // The members' tests once more under each mutant they declare, where the members passed:
    // a test that is red already says nothing of a mutant.
    if let Some(members) = trees.iter().find(|t| t.members) {
        let left_out = if failed.iter().any(|(what, _)| *what == members.what) {
            Some("the members failed")
        } else if !inv.mutants_asked() {
            Some("--full or --mutants runs them")
        } else {
            mutants::narrowed(&inv)
        };
        match left_out {
            Some(why) => {
                if let Some(line) = mutants::left_out(cfg, &inv, why) {
                    println!("\n{line}");
                }
            },
            None => {
                let came = mutants::run(cfg, &inv);
                ran += usize::from(came != mutants::Outcome::None);
                could_not_run |= came == mutants::Outcome::CouldNotRun;
                if matches!(
                    came,
                    mutants::Outcome::Failed | mutants::Outcome::CouldNotRun
                ) {
                    fail(&mut failed, "mutants", &cfg.mock_dir);
                }
            },
        }
    }

    // Last, since building the members writes the workspace lockfile, which is
    // one of the benches' inputs: the digest taken here is of the tree the arms
    // are about to be built from, and the record is written only if it is the
    // tree they were built from.
    if has_benches {
        let before = test_benches::digest(&cfg.repo_root, &cfg.mock_dir, &bench_dir);
        println!("\n=== benches : {} ===", bench_dir.display());
        println!("    (compiled per arm with generated manifests, never a member)");
        // `--release` and a profile the tree knows reach it, and nothing else of the line.
        let given = test_route::bench(&bench_dir, &words);
        for note in &given.notes {
            println!("    ({note})");
        }
        let bench_args: Vec<&str> = given.words.iter().map(String::as_str).collect();
        // A bench crate whose cargo could not be started is a tree that could not be started.
        let ended = crate::bench::test_tree(cfg, &bench_args);
        if ended == Ran::NotStarted {
            could_not_run = true;
        }
        if ended != Ran::Passed {
            fail(&mut failed, "benches", &bench_dir);
        } else if !inv.read_only {
            let after = test_benches::digest(&cfg.repo_root, &cfg.mock_dir, &bench_dir);
            // A pass in a profile of the caller's is not a pass of the benches as a bare run
            // builds them, so it is not recorded as one.
            if given.words.is_empty()
                && test_benches::recordable(before.as_deref(), after.as_deref())
                && let Some(d) = after
            {
                test_benches::record_green(&cfg.mock_dir, &d);
            }
        }
    }

    println!();
    if failed.is_empty() {
        println!("{}", test_benches::summary(ran, skipped_benches));
        ExitCode::SUCCESS
    } else {
        for (what, dir) in &failed {
            eprintln!("mock test: FAILED {what} at {}", dir.display());
        }
        eprintln!(
            "{}",
            test_benches::failure_summary(failed.len(), ran, skipped_benches)
        );
        exit::code(if could_not_run { exit::COULD_NOT_RUN } else { exit::FAILED })
    }
}

/// How a tree's `cargo test` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ran {
    /// It ran and passed.
    Passed,
    /// It ran, and a test or the build failed.
    Failed,
    /// It never started, and the error of the start was said.
    NotStarted,
}

/// Reads a tree's `cargo test` from what starting it gave. Where the start itself failed, the
/// error is the start's and no test ran, so the tree could not be started; every status cargo
/// ended with is a run.
pub(crate) fn how_it_ran(status: std::io::Result<std::process::ExitStatus>, dir: &Path) -> Ran {
    match status {
        Ok(s) if s.success() => Ran::Passed,
        Ok(_) => Ran::Failed,
        Err(e) => {
            eprintln!(
                "mock test: cargo could not be started in {}: {e}",
                dir.display()
            );
            Ran::NotStarted
        },
    }
}

/// Whether a members tree names members, the run names no package of its own, and every member
/// is among the `exclude`d: the tree would be given an empty list of `-p`.
fn every_member_excluded(members: &[String], asked: &[String], exclude: &[String]) -> bool {
    !members.is_empty() && asked.is_empty() && members.iter().all(|m| exclude.contains(m))
}

/// The cargo arguments of a members tree whose workspace manifest is above the mock
/// directory: `-p` for each of `members`, less the `exclude`d, in place of the workspace
/// selection the caller gave.
///
/// A bare `cargo test` from `mock/` runs the root package where the manifest is also one, and
/// `--workspace` runs every member, those outside `mock/` too. So a run that names no package
/// of its own gets the members under `mock/` by name, and its `--workspace`, `--all` and
/// `--exclude <name>` are left out, since the list is what they would have chosen. A run that
/// names a package, and a tree with no members to name, keep their arguments as they are.
fn with_members_named(
    members: &[String],
    asked: &[String],
    exclude: &[String],
    args: &[&str],
) -> Vec<String> {
    if members.is_empty() || !asked.is_empty() {
        return args.iter().map(|a| a.to_string()).collect();
    }
    let mut out: Vec<String> = members
        .iter()
        .filter(|m| !exclude.contains(m))
        .flat_map(|m| ["-p".to_string(), m.clone()])
        .collect();
    let mut after_separator = false;
    let mut skip_value = false;
    for a in args {
        if skip_value {
            skip_value = false;
            continue;
        }
        if !after_separator {
            match *a {
                "--workspace" | "--all" => continue,
                "--exclude" => {
                    skip_value = true;
                    continue;
                },
                "--" => after_separator = true,
                _ if a.starts_with("--exclude=") => continue,
                _ => {},
            }
        }
        out.push(a.to_string());
    }
    out
}

/// `cargo test` for one tree. The `--target-dir` and the generated `--config`
/// come before `args`, so a `--` the caller passed still separates cargo's
/// flags from the test binary's, and a `--config` of theirs comes later and
/// wins.
pub(super) fn plain_command(
    dir: &Path,
    target_dir: Option<&PathBuf>,
    cargo_config: Option<&Path>,
    args: &[&str],
) -> std::process::Command {
    let mut cmd = crate::entry::cargo_gate::cargo(dir, &["test"]);
    if let Some(dir) = target_dir {
        cmd.arg("--target-dir").arg(dir);
    }
    if let Some(c) = cargo_config {
        cmd.arg("--config").arg(c);
    }
    // A failed binary does not stop the ones after it, as under nextest, unless the caller gave
    // the word themselves: cargo refuses it twice. Before the caller's words, so a `--` of theirs
    // still separates cargo's flags from the test binaries'.
    let given = args.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    if !crate::suite::flags::says_when_to_stop(crate::suite::flags::Runner::Cargo, &given) {
        cmd.arg("--no-fail-fast");
    }
    cmd.args(args);
    cmd
}

/// How many trees this run actually tested.
///
/// The benches tree is run beside `trees` rather than inside it, for the
/// reason stated where the walk skips it, so the population the report counts
/// is not the population the loop iterates.
fn ran_count(trees: usize, has_benches: bool) -> usize {
    trees + usize::from(has_benches)
}

/// One target directory for every tree here that is its own cargo root.
///
/// The empty `[workspace]` table that keeps a tool crate out of the consumer's
/// dependency graph also makes it its own root, so cargo builds it into a
/// `target/` beside its own manifest and shares nothing with its neighbours.
/// Six tool crates in one repository compile thirteen dependency crates each,
/// `tree-sitter` and the `regex` stack among them, with only the leaf
/// differing. The mechanism and its controls are in
/// `mock/research/202608151554_probes/standalone-target-dir-sharing/`.
///
/// The lint crate joins them rather than getting a directory of its own,
/// because it takes the tools as path dependencies and so wants the same
/// compiled copies.
///
/// The members tree is not redirected, which is what `own_root` on [`Tree`]
/// decides. Its default is `mock/target/`, which a plain `cargo test` in
/// `mock/` and every other cargo invocation this engine makes already use, so
/// pointing it elsewhere would stop it sharing rather than start it.
///
/// `mock bench test` reached the same shape first, for the same reason on a
/// larger tree; see the target directory it passes in `bench.rs`.
fn shared_target_dir(cfg: &Config, trees: &[Tree], args: &[&str]) -> Option<PathBuf> {
    // Nothing to share means nothing to create. A repository with members and
    // no tools and no generated lint crate would otherwise get an empty
    // `mock/target/mockspace-test/` it never writes into, which is the split
    // `build_dir.rs` exists to keep clean.
    let wanted = trees.iter().any(|t| t.own_root);
    let inherited = build_target_dir(&cfg.mock_dir);
    (wanted && may_share(args, inherited.as_deref()))
        .then(|| crate::build_dir::ensure_under_target(&cfg.mock_dir, &["mockspace-test"]))
}

/// The `--target-dir` this tree gets, if any.
///
/// One line, and it is a function so a test can assert the per-tree half of the
/// decision. Eight arms covered [`may_share`] and none covered this, which is
/// why a workspace member under `tools/` was redirected into a second build
/// tree with every test still green.
fn redirect_for<'a>(t: &Tree, shared: Option<&'a PathBuf>) -> Option<&'a PathBuf> {
    t.own_root.then_some(shared).flatten()
}

/// Every directory under `root` holding a `Cargo.toml`, one level down.
///
/// One level rather than a walk, because both `tools/` and `benches/` are flat
/// by convention and a walk would descend into each crate's own `target/` and
/// find the manifests cargo writes there.
fn crate_dirs(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join("Cargo.toml").exists())
        .collect();
    out.sort();
    out
}

/// Whether this crate's own manifest declares `[workspace]`, making it a cargo
/// root whose `target/` sits beside it and is shared with nothing.
///
/// The one question behind two decisions: whether cargo will refuse the crate
/// where it sits, and whether it needs a shared target directory. Reading it
/// once means the two cannot disagree, which is how a workspace member under
/// `tools/` came to be redirected into a second build tree.
fn declares_its_own_workspace(crate_dir: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(crate_dir.join("Cargo.toml")) else {
        return false;
    };
    // Parsed rather than searched. A substring match reads a commented-out
    // table, or the word inside a description string, as a root, and gets the
    // answer backwards in the direction that matters: the crate is then given a
    // shared target directory it must not have, or denied one it should.
    // A manifest that does not parse is not a root, which is the same answer an
    // absent one gives and is what cargo will say about it too.
    //
    // `[workspace.package]` and its siblings count. They define the `workspace`
    // key just as the bare table does, so cargo reads the manifest as a root
    // either way, and only the bare-table spelling was being looked for.
    //
    // A different question from `cargo_gate::is_memberless_virtual_workspace`,
    // which asks whether a root has anything to build. Both read the same file
    // and neither answers the other, so they stay separate.
    text.parse::<toml_edit::DocumentMut>()
        .is_ok_and(|doc| doc.get("workspace").is_some())
}

/// Whether a crate sits inside a workspace directory without being a member and
/// without declaring itself a root.
///
/// Asked of cargo from the crate's directory, which refuses a crate that is neither a member
/// of the workspace it sits in nor excluded from it. The manifest is not read: a path in
/// `exclude` or in a comment is no membership, and a glob is.
fn is_orphaned(crate_dir: &Path, mock_dir: &Path) -> bool {
    crate_dir.starts_with(mock_dir)
        && !declares_its_own_workspace(crate_dir)
        && workspace::refuses_where_it_sits(crate_dir)
}

/// The members tree of the mock directory's workspace, as the members to name: `None` where
/// there is none to run, `Some` of the members under `mock/` where the manifest is above it
/// and `Some` of none where the manifest is the mock directory's own, which cargo runs whole.
///
/// The workspace is what cargo names ([`workspace::locate`]). A manifest above the mock
/// directory is the mock's only where the member list says one of its members is at or under
/// it, so a root workspace that holds a launcher beside `mock/` is not. Where that list cannot
/// be read the tree is still run and cargo says why it fails.
fn members_tree(cfg: &Config) -> Option<Vec<String>> {
    let own = cfg.mock_dir.join("Cargo.toml");
    match workspace::locate(&cfg.mock_dir, &cfg.repo_root) {
        Located::Within(ws) if same_file(&ws, &own) => {
            if crate::entry::cargo_gate::is_memberless_virtual_workspace(&cfg.mock_dir) {
                println!(
                    "note: {} declares no workspace member, so there is nothing for a plain\n      \
                     cargo test to reach. The trees below are the ones that matter here.",
                    ws.display()
                );
                None
            } else {
                Some(Vec::new())
            }
        },
        Located::Within(ws) => {
            match crate::suite::graph::Graph::read(&cfg.mock_dir) {
                Ok(graph) if graph.members.is_empty() => None,
                Ok(graph) => Some(graph.members),
                Err(e) if crate::entry::cargo_gate::diagnostic_is_no_members(&e) => None,
                Err(e) => {
                    eprintln!(
                        "note: {e}; the members of {} are run as cargo reads them",
                        ws.display()
                    );
                    Some(Vec::new())
                },
            }
        },
        Located::Outside(ws) => {
            eprintln!(
                "note: cargo names {} as the workspace of {}, which is outside {}, so it is \
                 not taken for the members.",
                ws.display(),
                cfg.mock_dir.display(),
                cfg.repo_root.display()
            );
            None
        },
        Located::Nothing => None,
    }
}

/// Whether two paths are one file, with their links resolved.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

#[cfg(test)]
#[path = "test_tests.rs"]
mod tests;

/// The lints tree of the copy this run wrote, or `None` where it wrote none.
fn lints_tree(copy: Option<&Path>) -> Option<Tree> {
    copy.map(|dir| {
        Tree {
            what:     test_lints::WHAT,
            dir:      dir.to_path_buf(),
            because:  test_lints::BECAUSE,
            own_root: true,
            members:  false,
            packages: Vec::new(),
        }
    })
}
