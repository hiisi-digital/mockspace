//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_manifest::call::{self, Call};

use super::*;

/// Whether a pack contributes no lints of any kind.
///
/// The statically-linked path passes lints in directly; only an empty pack means
/// the engine should try loading this repo's cdylib instead.
fn pack_is_empty(pack: &LintPack) -> bool {
    pack.crate_lints.is_empty()
        && pack.workspace_lints.is_empty()
        && pack.repo_lints.is_empty()
        && pack.message_lints.is_empty()
        // Tools count. A statically-linked pack carrying only tools is not
        // empty, and treating it as empty would discard it and try to load a
        // cdylib over the top.
        && pack.tools.is_empty()
}

/// The code a run ends with where the lint pack would not build. The test verb ends with the
/// code of a verb that could not run, which the readiness report reads; every other verb keeps
/// the failure it has, since the git hooks and scripts read what those end with.
fn could_not_load_the_pack(args: &[String]) -> ExitCode {
    pack_failure_code(
        first_positional(args),
        args.iter().any(|a| a == "--lint-only"),
    )
}

/// Whether `mock test` runs the maker tools ahead of its trees: every run but a read-only one,
/// which regenerates nothing in the tree. Read by the verb's one reader of its words, so a
/// `--read-only` after `--` or taken as a flag's value is not the verb's.
fn runs_the_makers(test_args: &[&str]) -> bool {
    !crate::suite::args::parse(test_args).read_only
}

fn pack_failure_code(verb: Option<&str>, lint_only: bool) -> ExitCode {
    if verb == Some("test") && !lint_only {
        crate::suite::exit::code(crate::suite::exit::COULD_NOT_RUN)
    } else {
        ExitCode::FAILURE
    }
}

/// The value following `flag` in `args`, if present.
fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// Which way the pre-push dependency gate goes for this invocation: the mode the
/// run is in, `deny_check` from the config, and `--deps-unchanged`, which says no
/// dependency input changes in the ranges it names and is checked here
/// (`deny::claim`). `--scope infra` says nothing of the kind: a crate can be called
/// `infra`, and a hook generated before the flag existed sends `--scope infra`
/// for ranges that do change a manifest.
fn deny_gate(
    args: &[String],
    mode: LintMode,
    enabled: bool,
    repo_root: &Path,
) -> crate::deny::Gate {
    let claim = crate::deny::claim::Claim::of(args);
    crate::deny::gate(mode == LintMode::Push, enabled, &claim, repo_root)
}

/// Whether this invocation is one that repairs or inspects rather than gates.
///
/// These stay usable when the pack will not build, because `clean` and
/// `migrate` are among the ways a broken pack gets fixed, and refusing to run
/// them would leave the repo with no route out. Everything else gates, so
/// everything else blocks.
fn is_recovery_command(args: &[String]) -> bool {
    const RECOVERY: &[&str] =
        &["clean", "activate", "deactivate", "status", "migrate", "registry-append"];
    // `data-refs commit` writes the ref and pushes it, so only the verbs that read, copy or restore are recovery.
    let reads_data_refs = args
        .iter()
        .skip(1)
        .position(|a| a == "data-refs")
        .is_some_and(|at| {
            args.get(at + 2).is_some_and(|verb| {
                matches!(
                    verb.as_str(),
                    "status"
                        | "verify"
                        | "instantiate"
                        | "update"
                        | "restore"
                        | "snapshot"
                        | "trailers"
                        | "paired"
                )
            })
        });
    reads_data_refs || args.iter().skip(1).any(|a| RECOVERY.contains(&a.as_str()))
}

/// Whether `subcmd` is both a builtin name and the name of a discovered tool,
/// which means the tool can never be reached: the literal match arm for the
/// builtin claims the name first, so the catch-all arm that would dispatch to
/// the tool is never entered for it.
///
/// Checked here, against the one name actually about to be dispatched, rather
/// than inside `tool::run`'s catch-all arm: `other` in that arm is never one
/// of the fifteen literal match-arm names, so a check placed there can never
/// see a collision, which is exactly the bug this replaces.
///
/// **Does not cover `help`.** `mock help` returns before this function is
/// ever reached (see the `FIXME` above `call::asks_for_help`), so a tool
/// named `help` is shadowed too, silently, and this function cannot see it
/// happen. It still correctly reports `true` for `("help", pack)` if asked,
/// which is why `help_itself_is_a_shadowing_name_too` below is a fact about
/// this function's logic and not evidence that the real dispatch path
/// catches the case.
fn tool_is_shadowed_by_a_builtin(subcmd: &str, pack: &LintPack) -> bool {
    super::tool::builtin_collision(subcmd) && pack.tools.iter().any(|t| t.name() == subcmd)
}

/// Every tool name `mock <name>` can reach: the directories under
/// `<mock>/tools/`, plus whatever the loaded pack registered.
///
/// The directory listing alone was the whole answer once, and it stopped being
/// one when a lint pack gained the ability to ship tools. A pack tool has no
/// directory in the consumer, by design, since not needing one is the reason a
/// pack ships it. So it registered, `mock tools` listed it off the pack, and
/// `mock <name>` reported it as not a subcommand: advertised and unreachable,
/// and the only consumer where it appeared to work was one that still had its
/// own copy of the same name, which is exactly the copy adopting a pack
/// deletes.
///
/// **The cheapness the directory listing bought is kept.** The point of
/// answering from the filesystem was that a typo must not compile a cdylib to
/// discover it was a typo, and that still holds: the pack here is one the
/// caller already loaded, so consulting it builds nothing. Where no pack was
/// loaded it is empty and this is the directory listing it always was.
fn dispatchable_tool_names(mock_dir: &Path, pack: &LintPack) -> Vec<String> {
    let mut names = bootstrap::tool_names(mock_dir);
    names.extend(pack.tools.iter().map(|t| t.name().to_string()));
    names.sort_unstable();
    names.dedup();
    names
}

/// The value-taking globals the tool consumes before any subcommand sees
/// them. Their values must never be read as a subcommand name, and must never
/// be forwarded to one.
pub(super) const VALUE_GLOBALS: [&str; 3] = ["--dir", "--scope", "--mockspace-lint-rules-dep"];

/// The words of a call without the program, as [`mockspace_manifest::call`] reads them.
fn words(args: &[String]) -> &[String] {
    args.get(1 ..).unwrap_or_default()
}

/// Whether a call keeps the gate installed and active before it runs: work alone does. A query
/// changes nothing, the gate a hook's call belongs to is there, and `deactivate` takes it down. The
/// launcher in front of the engine asks the same function.
fn sets_the_gate_up(args: &[String]) -> bool {
    call::of(words(args)) == Call::Work
}

/// The first argument that is neither a flag nor a flag's value.
fn first_positional(args: &[String]) -> Option<&str> {
    call::verb(words(args))
}

/// Prints the general help where what a call for help asked about cannot be loaded, with the reason
/// ahead of it: a call for help is not refused.
fn general_help_since(why: &str) -> ExitCode {
    eprintln!("mock: the project's tools could not be read, so this is the general help.");
    for line in why.lines() {
        eprintln!("  {line}");
    }
    help::print_help()
}

/// The tool this run is of, when it is a run of one project tool and nothing
/// else: the first positional names a directory under `tools_dir` that holds a
/// `Cargo.toml` and is not a builtin's name.
///
/// Such a run needs that tool's crate and none of the lints, since a tool is
/// handed paths and arguments and no pack (`ToolContext`). Building the lints
/// and every other tool first is what a ticket add waited minutes on, and it
/// also made the add depend on every private dependency of every other tool.
/// A builtin's name is never cut, because `tool_is_shadowed_by_a_builtin`
/// answers for it against the whole pack.
fn scoped_tool<'a>(args: &'a [String], tools_dir: &Path) -> Option<&'a str> {
    // A tool asked about is described from the whole pack, whichever way it is asked, and a name
    // declared twice refuses no call for help.
    if super::help_for::target(args).is_some() {
        return None;
    }
    let name = first_positional(args)?;
    if super::tool::builtin_collision(name) || name.contains(['/', '\\']) || name.starts_with('.') {
        return None;
    }
    tools_dir
        .join(name)
        .join("Cargo.toml")
        .is_file()
        .then_some(name)
}

/// Every argument that follows `subcmd`, **flags included**.
///
/// `positional_args` exists to FIND the subcommand, so it drops every flag.
/// Using that same filtered list as the subcommand's argument vector is what
/// made `mock bench test --release` run a debug pass: the flag was dropped
/// here, before `bench::cmd` could forward it, so the `extra` forwarding in
/// `cmd_run`, `cmd_report` and `cmd_test` was unreachable through the only
/// entry point the tool has. The flag was accepted, discarded, and the run
/// reported a pass.
///
/// A flag before the subcommand is the tool's; a flag after it belongs to the
/// subcommand and is handed over verbatim. The three value-taking globals are
/// consumed wherever they appear, so their values cannot leak into the
/// subcommand's argv.
fn subcommand_args<'a>(args: &'a [String], subcmd: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut skip_next = false;
    let mut seen = false;
    for arg in args.iter().skip(1) {
        if skip_next {
            skip_next = false;
            continue;
        }
        if VALUE_GLOBALS.contains(&arg.as_str()) {
            skip_next = true;
            continue;
        }
        if !seen {
            if arg == subcmd {
                seen = true;
            }
            continue;
        }
        out.push(arg.as_str());
    }
    out
}

/// The blocking message for a pack that would not build.
///
/// It names the failure, says what it costs, and lists the causes worth
/// checking first. The stale-branch case leads because it is the one that has
/// actually happened: a pack pinned to a branch that stopped moving keeps
/// resolving cleanly to an old head while the engine moves on, so the two
/// drift apart with nothing in either repository looking wrong.
///
/// What the build reported comes last, because a reader who keeps only the end of the output has
/// to read what failed there and not the list of causes. The two-copies cause is listed only
/// where the report says cargo printed it: it used to be listed for every failure, and a pack
/// repository cargo could not read was read as that.
fn explain_lint_load_failure(cfg: &Config, err: &impl std::fmt::Display) -> String {
    let report = err.to_string();
    let mut s = String::new();
    s.push_str("this repo's custom lints could not be built, so no lint below\n");
    s.push_str("them ran. Nothing was checked.\n");
    s.push_str("\n  declared in:\n    ");
    s.push_str(&cfg.config_path.display().to_string());
    s.push_str("\n\n  what to check, most likely first:\n");
    s.push_str(
        "    - a `[lint-crates]` entry pinned to a branch that has stopped\n\
         \x20     moving. The head still resolves, so nothing looks stale, but the\n\
         \x20     pack ages against an engine that keeps moving. Point it at the\n\
         \x20     branch the pack is actually developed on.\n",
    );
    s.push_str(
        "    - a `[lint-crates]` key that is not the pack's package name. It is\n\
         \x20     used verbatim as the cargo dependency name and as the Rust\n\
         \x20     identifier, so a renamed pack needs the key renamed with it.\n",
    );
    s.push_str(
        "    - a local lint in this repo's lints directory still on an older\n\
         \x20     trait shape than the engine expects.\n",
    );
    if report.contains(crate::custom_lints::TWO_COPIES_FOUND) {
        s.push_str(
            "    - `E0308` between `LintPack` and `LintPack`, which cargo printed.\n\
             \x20     It is two copies of `mockspace-lint-rules` in one graph rather\n\
             \x20     than anything in the source it names. The `[patch]` of the\n\
             \x20     generated manifest holds them to one when it finds cargo's\n\
             \x20     checkout of the engine's revision, so look for a pack or a tool\n\
             \x20     naming the engine's repository by a url that is neither its\n\
             \x20     `https://` nor its `ssh://git@` form.\n",
        );
    }
    s.push_str("\n  the build reported:\n");
    for line in report.lines() {
        s.push_str("    ");
        s.push_str(line);
        s.push('\n');
    }
    s
}

/// Configures a loaded pack from the project's config: each lint from `[lints.<name>]` and each
/// tool from `[tools.<name>]`. A key a tool does not declare is not handed over here, and the run
/// of that tool refuses it (`entry::tool`). One function so the dispatcher and its tests configure
/// the same way.
pub(crate) fn configure_pack(pack: &mut LintPack, cfg: &Config) {
    pack.configure_from(&cfg.lint_overrides);
    pack.configure_tools(&cfg.tool_params);
}

pub(crate) fn run_inner(pack: &LintPack) -> ExitCode {
    // The engine runs as a grandchild of git hooks, whose exported repo-location
    // GIT_* variables poison every `git` this process spawns from a different
    // working directory. Drop them before anything else runs.
    //
    // SAFETY: this is the first statement of every entry into the engine
    // (`run` and `run_with_custom_lints` both land here before doing anything
    // else); no thread has been spawned yet.
    unsafe { sanitize_git_env() };
    // every git this process runs is the engine's, and the monitor of the data refs copies nothing
    // for it, since the engine copies the instances itself
    //
    // Every child inherits `MOCKSPACE_IN_ENGINE`, and its children too: a git run by a tool, a
    // lint or a hook this engine starts copies nothing through the monitor either, while the hooks
    // that git runs still copy (they test `MOCKSPACE_SNAPSHOT` alone).
    //
    // SAFETY: as above.
    unsafe { crate::data_refs::mark_engine_process() };
    let _loads = registry::LoadsOfARun::start();

    let args: Vec<String> = std::env::args().collect();

    // Help resolves before anything else, and in particular before project
    // discovery. `mock --help` outside a project used to answer "no mockspace.toml
    // found", which is the right answer to "run the workflow here" and the wrong
    // answer to "what does this tool do" -- the question a reader outside a project
    // is most likely to be asking, and often the first thing anyone types.
    // FIXME: a tool directory literally named `help` is still silently
    // unreachable, and `tool_is_shadowed_by_a_builtin` below can never catch
    // it: `mock help` returns here before `mock_dir` is even resolved, let
    // alone before any pack is loaded, so this fires first every time. The
    // flag spellings (`--help`, `-h`, `-?`) cannot collide with anything (no
    // filesystem lets a directory be named `--help`), so only the bare word
    // is at risk, and closing it would mean resolving `mock_dir` and running
    // `bootstrap::tool_names` (cheap, filesystem-only, no pack needed) before
    // this check, without breaking `mock --help` working outside a project at
    // all, which is what this ordering exists for. Left as the one case the
    // relocated collision check does not reach.
    //
    // `mock help <name>`, and `mock <name> --help`, which asks the same, is
    // the one shape let through: a builtin is described here, with no project,
    // and a project tool is described once the pack is loaded below, since its
    // declaration lives there. Outside a project there is no pack to describe
    // it from, so the general help answers instead, as it did before the name
    // could be asked about.
    if call::asks_for_help(words(&args)) {
        match super::help_for::target(&args) {
            Some(name) if super::help_for::is_builtin(name) => {
                return super::help_for::print_builtin(name);
            },
            Some(_) if super::help_for::project_reachable(&args) => {},
            Some(_) => return help::print_help(),
            None => return help::print_help(),
        }
    }

    // The registry merge driver is called by git in the middle of a merge, on
    // three temp files, and needs no project: discovery, the gate and a lint
    // pack that may have to build are all work a merge must not wait on.
    if first_positional(&args) == Some("merge-registry") {
        return crate::registry::merge::run(&subcommand_args(&args, "merge-registry"));
    }

    // Registering the drivers in the user's git config needs no project either.
    if first_positional(&args) == Some("register-drivers") {
        // It edits the configuration of the repository it stands in, project or none.
        let here = std::env::current_dir().unwrap_or_default();
        if call::is_cargos(&here) {
            eprintln!("error: {}", call::refusal_in_cargos(&here));
            return ExitCode::FAILURE;
        }
        return crate::bootstrap::run_register_drivers(&subcommand_args(&args, "register-drivers"));
    }

    // The same for the driver that keeps both sides' additions to a file that only grows.
    if first_positional(&args) == Some("merge-additions") {
        return crate::append_merge::run(&subcommand_args(&args, "merge-additions"));
    }

    // The same for the driver that refuses two closed rounds sharing an id.
    if first_positional(&args) == Some("merge-round-meta") {
        return crate::design_round::round_merge::run(&subcommand_args(&args, "merge-round-meta"));
    }

    // A hook's red gate is reported by this, from files it captured: no project.
    if first_positional(&args) == Some("gate-report") {
        return crate::gate_report::run(&subcommand_args(&args, "gate-report"));
    }

    // The test-history driver is the same kind of call: three temp files, no project.
    if first_positional(&args) == Some("merge-test-history") {
        return crate::suite::history_merge::run(&subcommand_args(&args, "merge-test-history"));
    }

    // Determine mock directory, the one way help asks the same question: see
    // `discover_mock_dir` for the order and why the last arm is `design_rounds/`.
    let cwd = std::env::current_dir().unwrap();
    let mock_dir = match discover_mock_dir(&args, &cwd) {
        Ok(dir) => dir,
        Err(NoProject::DirWithoutValue) => {
            eprintln!("error: --dir requires a path argument");
            return ExitCode::FAILURE;
        },
        Err(NoProject::NotFound) => {
            eprintln!(
                "error: no mockspace.toml found. Run from a mockspace directory or use --dir <path>"
            );
            return ExitCode::FAILURE;
        },
    };

    let asked_about = super::help_for::target(&args);
    let cfg = match Config::try_from_dir(&mock_dir) {
        Ok(cfg) => cfg,
        Err(why) if asked_about.is_some() => return general_help_since(&why),
        Err(why) => {
            eprintln!("error: {why}");
            return ExitCode::FAILURE;
        },
    };

    // Before anything is read or written: cargo writes over what it checked out for itself.
    if call::is_cargos(&cfg.repo_root) && call::of(words(&args)) != Call::Deactivate {
        eprintln!("error: {}", call::refusal_in_cargos(&cfg.repo_root));
        return ExitCode::FAILURE;
    }

    // The pre-commit guard over the test-history files runs on every commit that
    // stages one, so it answers before the gate, the lint pack and the rest are
    // brought up.
    if first_positional(&args) == Some("check-test-history") {
        return crate::suite::history_guard::run(&cfg.repo_root, &cfg.mock_dir);
    }

    // The pre-commit gate of a commit staging rows of the console's direct namespaces alone. It
    // runs the registry check and nothing else, so it comes before the lint pack is loaded and
    // before the gate is reinstalled, both of which cost far more than the check.
    if first_positional(&args) == Some("rows-gate") {
        return super::rows_gate::run(&cfg, |reg| {
            registry_gate(
                &cfg,
                reg,
                &registry::TextView::of(reg),
                &[],
                LintMode::Commit,
            )
        });
    }

    // A declared data ref with no instance reads as a directory with nothing in it, and a file a
    // ref holds that the branch still tracks is in two places. Either stops the run here, before
    // a lint or a tool reads the mock directory. The verbs that repair it are let through.
    if !is_recovery_command(&args)
        && first_positional(&args) != Some("data-refs")
        && let Err(why) = crate::data_refs::standing(&cfg)
    {
        if asked_about.is_some() {
            return general_help_since(&why.join("\n"));
        }
        eprintln!();
        for line in why {
            eprintln!("BLOCKED: {line}");
        }
        return ExitCode::FAILURE;
    }

    // Keep the durable gate installed and active with no user involvement. This
    // is the whole engine-side setup under the launcher+pin model; the dissolved
    // proxy model's self-install (the `.cargo` alias, the proxy, proxy-pin lock
    // tracking) is gone, not conditional. For work alone: see `sets_the_gate_up`.
    if sets_the_gate_up(&args) {
        bootstrap::ensure_gate(
            &cfg.repo_root,
            &cfg.mock_dir,
            &cfg.src_dirs,
            &cfg.nuke_marker,
            &cfg.config_path,
        );
    }

    // These read the mock directory and no generated crate, so they run before the lint pack is
    // loaded: loading it generates the crate and asks cargo whether it is fresh, which is most of
    // the cost of a call and nothing these two read.
    match first_positional(&args) {
        Some("registry-index") => {
            let rest: Vec<String> = subcommand_args(&args, "registry-index")
                .into_iter()
                .map(str::to_string)
                .collect();
            return super::registry_index::run(&cfg, &rest);
        },
        Some("sketches") => {
            let rest: Vec<String> = subcommand_args(&args, "sketches")
                .into_iter()
                .map(str::to_string)
                .collect();
            return crate::sketches::cmd(&cfg, &rest);
        },
        Some("test-units") => {
            let rest: Vec<String> = subcommand_args(&args, "test-units")
                .into_iter()
                .map(str::to_string)
                .collect();
            return crate::suite::layout_report::run(&cfg, &rest);
        },
        _ => {},
    }

    // Effective custom lints. The old proxy statically links them in and passes
    // them here; a launcher-run engine instead gets the pin-matched
    // `mockspace-lint-rules` dep via `--mockspace-lint-rules-dep` and loads this
    // repo's lints from a runtime cdylib. `loaded` holds the library so the
    // boxed lints' vtables outlive every use below; the shadowing binds the
    // effective slices for the rest of the function.
    let mut loaded = if pack_is_empty(pack) {
        match arg_value(&args, "--mockspace-lint-rules-dep") {
            Some(dep) => {
                let built = match scoped_tool(&args, &cfg.mock_dir.join("tools")) {
                    Some(tool) => {
                        match crate::custom_lints::load_tool(&cfg, &cfg.config_path, &dep, tool) {
                            Ok(crate::custom_lints::ToolLoad::Refused(d)) => {
                                return super::tool::refuse_duplicates(&d);
                            },
                            Ok(crate::custom_lints::ToolLoad::Loaded(l)) => Ok(l),
                            Err(e) => Err(e),
                        }
                    },
                    None => crate::custom_lints::load(&cfg, &cfg.config_path, &dep),
                };
                match built {
                    Ok(l) => l,
                    // A pack that will not build is a blocking failure, not a
                    // warning. Reporting it and carrying on runs every remaining
                    // gate with the repo's own lints absent and then reports a
                    // pass, which is the one outcome that cannot be allowed:
                    // silence and success are indistinguishable to the caller. It
                    // shipped that way, and one consumer took 194 commits over eight days
                    // with its pack missing before anyone read the line.
                    //
                    // The recovery and inspection commands are exempt, because
                    // some of them are how the failure gets fixed.
                    Err(e) if asked_about.is_some() => {
                        return general_help_since(&explain_lint_load_failure(&cfg, &e));
                    },
                    Err(e) if !is_recovery_command(&args) => {
                        eprintln!();
                        eprintln!("BLOCKED: {}", explain_lint_load_failure(&cfg, &e));
                        return could_not_load_the_pack(&args);
                    },
                    Err(e) => {
                        eprintln!("mock: custom lints unavailable: {e}");
                        eprintln!("mock: continuing because this command does not lint.");
                        None
                    },
                }
            },
            None => None,
        }
    } else {
        None
    };
    // A pack's lints arrive holding their constructors' defaults, because the
    // `lint_pack!` macro can only call a constructor. Nothing downstream gives
    // them the project's parameters: `check_crate_with_extra` configures the
    // builtins and skips the extras it was handed, and `check_message_with_extra`
    // configures nothing, both because they take their extras as a shared slice
    // and `configure` wants `&mut`. Here the pack is still owned, so this is
    // where it happens, once, for every kind.
    if let Some(l) = &mut loaded {
        configure_pack(&mut l.pack, &cfg);
    }
    let pack = match &loaded {
        Some(l) => &l.pack,
        None => pack,
    };

    // Subcommands: positional args that aren't flags or value-flag values.
    // `--dir` and `--scope` both take a value; their values must not be read
    // as a subcommand (a `--scope core` from a hook would otherwise look like
    // an unknown subcommand `core`).
    let positional_args: Vec<&str> = {
        let mut result = Vec::new();
        let mut skip_next = false;
        for arg in args.iter().skip(1) {
            if skip_next {
                skip_next = false;
                continue;
            }
            if VALUE_GLOBALS.contains(&arg.as_str()) {
                skip_next = true; // skip the value that follows
                continue;
            }
            if arg.starts_with('-') {
                continue;
            }
            result.push(arg.as_str());
        }
        result
    };

    // The second half of `mock help <name>`, for a name that is not a builtin:
    // the early help check let it through so the pack could be loaded.
    if let Some(name) = asked_about {
        return super::help_for::print_tool(
            pack,
            name,
            &dispatchable_tool_names(&cfg.mock_dir, pack),
        );
    }

    if let Some(&subcmd) = positional_args.first() {
        if tool_is_shadowed_by_a_builtin(subcmd, pack) {
            eprintln!(
                "mock: `{subcmd}` is a builtin subcommand, so the tool at \
                 {}/tools/{subcmd} can never be reached.",
                cfg.mock_dir.display()
            );
            eprintln!("  rename the directory; the directory name is the subcommand.");
            return ExitCode::from(2);
        }
        match subcmd {
            // Lint one authored message. The commit-msg and pre-push hooks call
            // this, and so will the agent hooks, so every surface reaches the
            // same configured policy instead of each carrying its own copy.
            "check-message" => {
                let domain_arg = arg_value(&args, "--domain").unwrap_or_default();
                let Some(domain) = message::parse_domain(&domain_arg) else {
                    eprintln!(
                        "mock check-message: --domain must be one of: {}",
                        message::DOMAIN_TOKENS.join(", ")
                    );
                    return ExitCode::FAILURE;
                };
                let (text, origin) = match arg_value(&args, "--file") {
                    Some(f) => {
                        match message::read_message_file(std::path::Path::new(&f)) {
                            Ok(t) => (t, f),
                            Err(e) => {
                                eprintln!("mock check-message: {e}");
                                return ExitCode::FAILURE;
                            },
                        }
                    },
                    None => {
                        // No `--file`: read the message from stdin, which is how
                        // an agent hook passes text it extracted from a command.
                        //
                        // FIXME: a non-UTF-8 commit message (a repo with
                        // `i18n.commitEncoding` set, say) makes this error and
                        // takes the whole batch with it, naming no commit. Fails
                        // closed, so obstructive rather than dangerous, but on
                        // the `--not --remotes` widening path that covers all
                        // local history, so one legacy commit blocks every push.
                        // Wants lossy decoding per record once the batch path
                        // owns its own reader.
                        let mut buf = String::new();
                        if let Err(e) =
                            std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)
                        {
                            eprintln!("mock check-message: could not read stdin: {e}");
                            return ExitCode::FAILURE;
                        }
                        (buf, "<stdin>".to_string())
                    },
                };
                // Which gate tier applies. A commit-msg hook is the commit
                // gate, pre-push the push gate, so a project can warn locally
                // and block before sharing, as the severity tiers intend.
                let gate = match arg_value(&args, "--gate").as_deref() {
                    Some("push") => LintMode::Push,
                    Some("build") => LintMode::Build,
                    _ => LintMode::Commit,
                };
                let command = arg_value(&args, "--command");
                let tool = arg_value(&args, "--tool");

                // Who made the commit, when the caller knows. The commit-msg hook
                // reads both from `git var` and passes them here; a `--batch`
                // stream carries its own per record, so these flags are the
                // single-message path's only.
                let author = arg_value(&args, "--author")
                    .as_deref()
                    .and_then(message::clean_ident);
                let committer = arg_value(&args, "--committer")
                    .as_deref()
                    .and_then(message::clean_ident);

                // `--batch`: stdin carries many messages, NUL-separated, each
                // optionally prefixed with `<origin>\x1f`. One process handles
                // all of them because startup dominates the work: measured at
                // 468ms per invocation, so a 327-commit push costs about two
                // and a half minutes spawned per message and milliseconds here.
                //
                // Each message is still checked on its own. Concatenating them
                // into one call is what this exists to avoid: `check-message`
                // parses its input as a single message with a subject line, so
                // a blob's first line becomes the subject and every subject
                // after the first is read as body text.
                if args.iter().any(|a| a == "--batch") {
                    let (checked, failed) = message::run_batch(
                        &cfg,
                        pack,
                        gate,
                        domain,
                        &text,
                        &origin,
                        command.as_deref(),
                        tool.as_deref(),
                    );

                    if failed > 0 {
                        eprintln!();
                        eprintln!(
                            "BLOCKED: {failed} of {checked} message(s) violate the message policy."
                        );
                        return ExitCode::FAILURE;
                    }

                    // `--batch` is only ever invoked with something to check,
                    // so an empty stream means the caller produced nothing and
                    // the gate can say nothing about this push. Fail closed:
                    // silence and success being indistinguishable is how a repo
                    // took 194 commits with its pack missing before anyone read
                    // the line.
                    if checked == 0 {
                        eprintln!(
                            "BLOCKED: the message gate received no messages to check. Expected at \
                             least one; the caller produced an empty stream."
                        );
                        return ExitCode::FAILURE;
                    }

                    eprintln!("checked {checked} message(s)");
                    return ExitCode::SUCCESS;
                }

                let req = message::Request {
                    domain,
                    message: text,
                    origin,
                    command: command.as_deref(),
                    tool: tool.as_deref(),
                    author: author.as_deref(),
                    committer: committer.as_deref(),
                };
                return message::run(&cfg, pack, gate, &req);
            },
            // Ask one crate lint about an edit not yet made. The agent hook named
            // after a lint calls this, so it gives the lint's verdict and not a
            // second implementation of it.
            "check-edit" => {
                let (Some(lint_name), Some(file)) =
                    (arg_value(&args, "--lint"), arg_value(&args, "--file"))
                else {
                    eprintln!("mock check-edit: --lint <name> and --file <path> are both required");
                    return ExitCode::from(2);
                };
                let replacing = match arg_value(&args, "--replace") {
                    Some(f) => {
                        match std::fs::read_to_string(&f) {
                            Ok(t) => Some(t),
                            Err(e) => {
                                eprintln!("mock check-edit: could not read --replace {f}: {e}");
                                return ExitCode::from(2);
                            },
                        }
                    },
                    None => None,
                };
                let edits = match arg_value(&args, "--edits") {
                    Some(f) => {
                        let parsed = std::fs::read_to_string(&f)
                            .map_err(|e| e.to_string())
                            .and_then(|t| {
                                serde_json::from_str::<Vec<serde_json::Value>>(&t)
                                    .map_err(|e| e.to_string())
                            })
                            .and_then(|list| {
                                list.iter()
                                    .map(|v| {
                                        let s = |k: &str| v.get(k).and_then(|x| x.as_str());
                                        Some((
                                            s("old_string")?.to_string(),
                                            s("new_string")?.to_string(),
                                            v.get("replace_all")
                                                .and_then(|x| x.as_bool())
                                                .unwrap_or(false),
                                        ))
                                    })
                                    .collect::<Option<Vec<_>>>()
                                    .ok_or_else(|| {
                                        "an edit lacks old_string or new_string".to_string()
                                    })
                            });
                        match parsed {
                            Ok(v) => v,
                            Err(e) => {
                                eprintln!("mock check-edit: could not read --edits {f}: {e}");
                                return ExitCode::from(2);
                            },
                        }
                    },
                    None => Vec::new(),
                };
                let mut text = String::new();
                if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut text) {
                    eprintln!("mock check-edit: could not read stdin: {e}");
                    return ExitCode::from(2);
                }
                let mode = match arg_value(&args, "--gate").as_deref() {
                    Some("push") => LintMode::Push,
                    Some("build") => LintMode::Build,
                    Some("commit") | None => LintMode::Commit,
                    Some(other) => {
                        eprintln!(
                            "mock check-edit: unknown --gate `{other}`; expected commit, push or build."
                        );
                        return ExitCode::from(2);
                    },
                };
                return edit::run(&cfg, pack, &edit::Request {
                    lint: &lint_name,
                    file: std::path::Path::new(&file),
                    text,
                    replacing,
                    all: args.iter().any(|a| a == "--all"),
                    edits,
                    mode,
                });
            },
            "activate" => {
                match bootstrap::activate(&cfg.repo_root, &cfg.mock_dir) {
                    Ok(()) => {
                        eprintln!("mockspace hooks activated (core.hooksPath set)");
                        eprintln!("  user hooks in .git/hooks/ will still run");
                        eprintln!("  deactivate with: cargo mock deactivate");
                        return ExitCode::SUCCESS;
                    },
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    },
                }
            },
            "deactivate" => {
                match bootstrap::deactivate(&cfg.repo_root) {
                    Ok(()) => {
                        eprintln!("mockspace hooks deactivated (core.hooksPath unset)");
                        eprintln!("  git will use .git/hooks/ directly");
                        return ExitCode::SUCCESS;
                    },
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    },
                }
            },
            "status" => {
                if bootstrap::is_active(&cfg.repo_root) {
                    eprintln!("mockspace hooks: active");
                } else {
                    eprintln!("mockspace hooks: inactive");
                    eprintln!("  activate with: cargo mock activate");
                }
                return ExitCode::SUCCESS;
            },
            "tools" => {
                let long = args.iter().any(|a| a == "--long");
                let listings = crate::tool_catalogue::enumerate(pack);
                let dupes = crate::tool_catalogue::duplicates(pack);
                if !dupes.is_empty() {
                    eprintln!(
                        "mock: {} project tool name(s) registered more than once: {}",
                        dupes.len(),
                        dupes.join(", ")
                    );
                    eprintln!("  `mock <name>` would run whichever loaded first.");
                }
                print!(
                    "{}",
                    if long {
                        crate::tool_catalogue::render_long(&listings)
                    } else {
                        crate::tool_catalogue::render_table(&listings)
                    }
                );
                return ExitCode::SUCCESS;
            },
            "lints" => {
                let listings = crate::lint_catalogue::enumerate(pack, &cfg.lint_overrides);
                let absent =
                    crate::lint_catalogue::configured_but_absent(pack, &cfg.lint_overrides);
                let dupes = crate::lint_catalogue::duplicates(pack);
                if !dupes.is_empty() {
                    eprintln!(
                        "mock: {} lint name(s) registered more than once: {}",
                        dupes.len(),
                        dupes.join(", ")
                    );
                    eprintln!(
                        "  both run, and one `[lints.<name>]` table governs both, so the listing \
                         below understates what is checking you."
                    );
                }
                print!(
                    "{}",
                    crate::lint_catalogue::render_table(&listings, &absent)
                );
                return ExitCode::SUCCESS;
            },
            "registry-append" => {
                return crate::registry::append::run(
                    &cfg,
                    &subcommand_args(&args, "registry-append"),
                );
            },
            "data-refs" => {
                let verb_args = subcommand_args(&args, "data-refs");
                return crate::data_refs::run_gated(
                    &cfg,
                    &verb_args,
                    &crate::data_refs::repo_lints_pass,
                );
            },
            "query" => {
                // The argument after the subcommand, not a fixed position:
                // `--dir` and friends may precede it.
                let expr = args
                    .iter()
                    .skip_while(|a| a.as_str() != "query")
                    .nth(1)
                    .map(String::as_str)
                    .unwrap_or("");
                return registry::query_for_run(&cfg, &cfg.repo_root, expr);
            },
            "links" => {
                let id = args
                    .iter()
                    .skip_while(|a| a.as_str() != "links")
                    .nth(1)
                    .map(String::as_str)
                    .unwrap_or("");
                return registry::links_for_run(&cfg, &cfg.repo_root, id);
            },
            "check" => {
                return cmd_check(&cfg);
            },
            "clean" => {
                return cmd_clean(&cfg);
            },
            "pdf" => {
                // Forward all args that follow "pdf", dropping --dir <val>
                // (already consumed above to determine cfg).
                let mut extra: Vec<&str> = Vec::new();
                let mut found_pdf = false;
                let mut skip_next = false;
                for a in args.iter().skip(1) {
                    if skip_next {
                        skip_next = false;
                        continue;
                    }
                    if a == "--dir" {
                        skip_next = true;
                        continue;
                    }
                    if !found_pdf {
                        if a == "pdf" {
                            found_pdf = true;
                        }
                        continue;
                    }
                    extra.push(a.as_str());
                }
                return pdf::cmd_pdf(&cfg.docs_dir, &cfg.repo_root, &extra);
            },
            "migrate" => return crate::migrate::run(&cfg, &subcommand_args(&args, "migrate")),
            "lock" | "deprecate" | "unlock" | "close" | "archive" => {
                let subcmd_opts = design_round::SubcmdOpts {
                    auto_commit: auto_commit_wanted(&args),
                };
                if subcmd != "close" && !take_names(&args).is_empty() {
                    eprintln!(
                        "error: --take belongs to `cargo mock close` and `{subcmd}` takes no such flag"
                    );
                    return ExitCode::from(2);
                }
                return match subcmd {
                    "lock" => design_round::cmd_lock(&cfg, &subcmd_opts),
                    "deprecate" => design_round::cmd_deprecate(&cfg, &subcmd_opts),
                    "unlock" => design_round::cmd_unlock(&cfg, &subcmd_opts),
                    "close" => {
                        design_round::cmd_close_taking(&cfg, &subcmd_opts, &take_names(&args))
                    },
                    "archive" => design_round::cmd_archive(&cfg, &subcmd_opts),
                    _ => unreachable!(),
                };
            },
            "round-id" => return design_round::cmd_round_id(&cfg),
            "rename-round" => {
                let subcmd_opts = design_round::SubcmdOpts {
                    auto_commit: auto_commit_wanted(&args),
                };
                let rest = subcommand_args(&args, "rename-round");
                return design_round::cmd_rename_round(&cfg, &subcmd_opts, &rest);
            },
            "bench" => {
                // Flags included: see `subcommand_args`. Taking these from
                // `positional_args` dropped every flag before the subcommand
                // could forward it.
                let bench_args = subcommand_args(&args, "bench");
                return bench::cmd(&cfg, &bench_args);
            },
            "test" => {
                let test_args = subcommand_args(&args, "test");
                if runs_the_makers(&test_args)
                    && let Err(failed) = super::make_first::run(&cfg, pack)
                {
                    return failed.ends_the_test_verb();
                }
                return super::test::run(
                    &cfg,
                    loaded.as_ref().and_then(|l| l.copy.as_deref()),
                    &test_args,
                );
            },
            "panel" => {
                let panel_args = subcommand_args(&args, "panel");
                return super::panel::run(&cfg, &panel_args);
            },
            other => {
                // A tool is a subcommand this binary does not know at compile
                // time. Its name is its directory under `<mock>/tools/`, or it
                // is one the loaded pack registered and has no directory here
                // at all. Neither costs a build to answer, which is the
                // property the directory listing was protecting: a typo must
                // not compile a cdylib to discover it was a typo.
                if dispatchable_tool_names(&cfg.mock_dir, pack)
                    .iter()
                    .any(|n| n == other)
                {
                    // Whether a cdylib was even asked for is the fact the
                    // not-found message turns on, and it is on this command
                    // line rather than inferable from an empty pack.
                    let dep_supplied = arg_value(&args, "--mockspace-lint-rules-dep").is_some();
                    return super::tool::run(
                        &cfg,
                        pack,
                        other,
                        &subcommand_args(&args, other),
                        dep_supplied,
                    );
                }
                // An unrecognised first positional is a mistyped subcommand,
                // not a reason to silently run the default full regeneration
                // (slow, and not what was asked). Report and exit non-zero.
                // The same set the test above used, so the "did you mean" and
                // the listing can never name a different population than the
                // one that would have dispatched.
                return super::help::unknown_subcommand(
                    other,
                    &dispatchable_tool_names(&cfg.mock_dir, pack),
                );
            },
        }
    }

    // --nuke: take a tier down so it can be rewritten from the tier above it.
    //
    // What it deletes is whatever `src_dirs` points at, which in a consumer is
    // their real source, so it names every file before it touches one and then
    // asks. The listing is the safeguard: a second flag only proves somebody
    // typed a second flag, while a list of paths is checkable against what they
    // meant to be standing in.
    //
    // A clean tree is still required, and that is a different guard from the
    // question below. `--y` says do not ask; nothing says recover this for me.
    if let Some(request) = crate::entry::nuke::read_request(&args) {
        let request = match request {
            Ok(r) => r,
            Err(why) => {
                eprintln!("--nuke: {why}");
                return ExitCode::FAILURE;
            },
        };

        if let Err(why) = crate::entry::nuke::tree_is_recoverable(&cfg.repo_root) {
            eprintln!("--nuke refused: {why}");
            eprintln!(
                "What it deletes is only recoverable from git, so it wants a tree \
                 with nothing in it that git does not already have."
            );
            return ExitCode::FAILURE;
        }

        let plan = crate::entry::nuke::plan_nuke(&cfg, request.tier);
        if plan.all_escaped() {
            // A tree that would have been damaged, so it refuses rather than
            // reporting nothing to do. `src_dirs` pointing outside the repository
            // reaches here, and so does a crate whose `lib.rs` is a symlink.
            plan.describe(&cfg.repo_root);
            eprintln!();
            eprintln!("--nuke refused: every path found was refused, for the reasons above.");
            return ExitCode::FAILURE;
        }
        if plan.is_empty() {
            eprintln!("--nuke: nothing to take.");
            return ExitCode::SUCCESS;
        }
        plan.describe(&cfg.repo_root);

        if request.ask && !crate::entry::nuke::confirm() {
            eprintln!("--nuke: left alone.");
            return ExitCode::FAILURE;
        }
        eprintln!();
        return crate::entry::nuke::apply(&plan, &cfg);
    }

    let lint_only = args.iter().any(|a| a == "--lint-only");
    // Generation and nothing else: no `cargo check`, no lints. What a merge
    // hook runs, where the question is only whether the generated files match
    // the merged tree. `--stage` and `--commit-regenerated` then put them in
    // the commit being made, or in a follow-up commit.
    let generate_only = args.iter().any(|a| a == "--generate-only");
    let stage_generated = args.iter().any(|a| a == "--stage");
    // The follow-up commit's subject says what it follows: a merge, or a rebase.
    let commit_regenerated = args.iter().find_map(|a| {
        match a.as_str() {
            "--commit-regenerated" => Some(bootstrap::FOLLOW_UP_SUBJECT),
            "--commit-regenerated=rebase" => Some(bootstrap::FOLLOW_UP_SUBJECT_REBASE),
            _ => None,
        }
    });
    let doc_only = args.iter().any(|a| a == "--doc-only");
    let mode = if args.iter().any(|a| a == "--commit") {
        LintMode::Commit
    } else if args.iter().any(|a| a == "--strict") {
        LintMode::Push
    } else {
        LintMode::Build
    };

    // Pre-commit auto-fix: before a commit is linted, run the repo's own
    // `cargo fmt` and (optionally) `cargo clippy --fix` across every workspace
    // root the staged changes touch, then re-stage, so the commit lands
    // already-fixed. Config-gated (auto_fmt / auto_clippy_fix, both default
    // true) and best-effort: a fixer failure never blocks the commit.
    if mode == LintMode::Commit && (cfg.auto_fmt || cfg.auto_clippy_fix) {
        for action in crate::autofix::run(&cfg.repo_root, cfg.auto_fmt, cfg.auto_clippy_fix) {
            eprintln!("--- autofix: {action} ---");
        }
    }

    // A maker whose products git ignores runs before the lints that read them, when a product is missing or stale.
    if let Err(failed) = make_first::run(&cfg, pack) {
        return failed.code;
    }

    // --scope restricts linting to specific crates
    let scope_arg = args
        .iter()
        .position(|a| a == "--scope")
        .map(|i| args.get(i + 1).map(|s| s.as_str()).unwrap_or(""));

    let is_infra_only = scope_arg == Some("infra");

    // Pre-push dependency gate: cargo-deny (advisories, license compatibility
    // across the transitive graph, bans, sources). Blocks on a real violation;
    // skipped when deny.toml or cargo-deny is absent. Config-gated (deny_check,
    // default true). Stands down where `--deps-unchanged` says no dependency input
    // changes in the ranges it names and the diff of each agrees, so a push of
    // registry rows alone does not pay for a check of a dependency graph it did
    // not touch.
    match deny_gate(&args, mode, cfg.deny_check, &cfg.repo_root) {
        crate::deny::Gate::Off => {},
        crate::deny::Gate::StandDown => {
            if crate::deny::has_config(&cfg.repo_root) {
                eprintln!(
                    "--- deny: skipped, --deps-unchanged (no dependency input changes in the ranges it names) ---"
                );
            }
        },
        crate::deny::Gate::Run(refuted) => {
            if let Some(why) = refuted
                && crate::deny::has_config(&cfg.repo_root)
            {
                eprintln!("--- deny: --deps-unchanged is not taken, {why} ---");
            }
            match crate::deny::check(&cfg.repo_root, cfg.deny_check) {
                Ok(actions) => {
                    for action in actions {
                        eprintln!("--- deny: {action} ---");
                    }
                },
                Err(msg) => {
                    eprintln!();
                    eprintln!("BLOCKED: {msg}");
                    return ExitCode::FAILURE;
                },
            }
        },
    }

    // --- Detect nuked workspace ---
    // Verify the claims the narrowing flags make. Each exists to skip work that
    // cannot matter, and each was trusted rather than checked, which made both an
    // unintended bypass: --doc-only skips source lints, --scope skips whole
    // crates, and neither asked whether its premise held.
    let mock_rel_for_hatch = cfg
        .mock_dir
        .strip_prefix(&cfg.repo_root)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "mock".to_string());
    // The same layout the phase gates read, so a flag's claim is checked against
    // what they call source rather than against every `.rs` under the mock tree.
    let layout = mockspace_lint_rules::src_layout::SrcLayout::new(&cfg.mock_dir, &cfg.src_dirs);
    // Only the explicit flag is verified. A nuked workspace derives doc-only
    // internally below, and that derivation is the engine's own, not a claim a
    // caller made about what is staged.
    if doc_only
        && let Some(r) = escape_hatch::verify_doc_only(&cfg.repo_root, &mock_rel_for_hatch, &layout)
    {
        eprintln!("BLOCKED: {}", r.explain());
        return ExitCode::FAILURE;
    }
    if let Some(s) = scope_arg
        && let Some(r) = escape_hatch::verify_scope(&cfg.repo_root, &mock_rel_for_hatch, &layout, s)
    {
        eprintln!("BLOCKED: {}", r.explain());
        return ExitCode::FAILURE;
    }

    let workspace_nuked = detect_nuked_workspace(&cfg);

    let doc_only = if workspace_nuked {
        eprintln!("--- nuked workspace detected: skipping source checks ---");
        true
    } else {
        doc_only
    };

    if is_infra_only || workspace_nuked || lint_only || generate_only {
        eprintln!(
            "--- cargo check skipped ({}) ---",
            if workspace_nuked {
                "nuked"
            } else if generate_only {
                "generate-only"
            } else if lint_only {
                "lint-only mode"
            } else {
                "infra-only"
            }
        );
    } else {
        eprintln!("--- cargo check ---");
        // `cargo_gate::cargo` owns the rustup env stripping; see its docs.
        let status = cargo_gate::cargo(&cfg.mock_dir, &["check"])
            .status()
            .expect("failed to run cargo check");

        if !status.success() {
            // A repo whose taxonomy is still a design round's subject has no
            // workspace members, which cargo cannot check at all. Forgiven only
            // on cargo's own no-members diagnostic against a confirmed
            // memberless manifest; every other failure still fails the gate.
            if cargo_gate::forgives_failure(&cfg.mock_dir, &["check"]) {
                eprintln!("--- cargo check skipped (workspace has no members yet) ---");
            } else {
                eprintln!("cargo check failed");
                return ExitCode::FAILURE;
            }
        }

        // The tests a commit runs, gated as a lint is: `[test] commit` at `warn`
        // or `error` runs the cheap pass over the members the change reaches,
        // and only `error` blocks on a failure. `off` and `info`, the default
        // among them, run nothing, so a commit never waits on a suite unless
        // the repository asked it to.
        if mode == LintMode::Commit && cfg.test.commit_runs() {
            eprintln!("--- mock test --cheap ---");
            if super::test::run(&cfg, loaded.as_ref().and_then(|l| l.copy.as_deref()), &[
                "--cheap",
            ]) != ExitCode::SUCCESS
            {
                if cfg.test.commit_blocks() {
                    eprintln!(
                        "BLOCKED: the tests failed. `cargo mock test` reruns what failed; \
                         `[test] commit` in mockspace.toml sets this gate's level."
                    );
                    return ExitCode::FAILURE;
                }
                eprintln!(
                    "warning: the tests failed; `[test] commit = \"warn\"` lets the commit through."
                );
            }
        }
    }

    eprintln!("--- parsing crates ---");
    let crates = parse::discover_crates_in(&cfg.src_dirs, &cfg.crate_prefix);

    // Several crates and not one edge between them is far more often a parse
    // failure than a real architecture. It reads as neither, because nothing
    // errors: layering, document ordering and the structure graph all keep
    // working and agree on the same wrong answer, that every crate sits at one
    // level. Saying so costs a line and turns a silent wrong answer into a
    // question.
    if crates.len() > 1 && crates.values().all(|c| c.deps.is_empty()) {
        eprintln!(
            "  note: {} crates, no dependency edges between any of them. If they do depend on \
             each other, their manifests are not being read: check that the dependency lines sit \
             under a [dependencies] table and start with the crate prefix `{}`.",
            crates.len(),
            cfg.crate_prefix
        );
    }

    // --- The registry, once a run ---
    // Loaded once, from its files, and read by every step of the run after this: the lints, the
    // gate and the documents. Nothing between here and the documents writes a registry file.
    let registry = match registry::load_for_run(&cfg, &cfg.repo_root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        },
    };

    // --- Lints ---
    if !generate_only {
        eprintln!("--- running lints ---");

        // The registry, flattened once for both arms. A repo lint checking it gets
        // the same rows and the same reverse edges a document's `refsto` resolves
        // against, rather than a second reading of the same files.
        let lint_registry = &registry;
        let lint_text = registry::TextView::of(lint_registry);
        let lint_registry_view = registry::build_view(&lint_text, &cfg.registry_kinds);
        // The panel ledger lives here rather than in the lint crate, so the answer
        // is computed once and handed over, the same way the registry view is.
        let open_panels: Vec<String> = crate::panel::load_all(&cfg.mock_dir)
            .into_iter()
            .filter(crate::panel::is_open)
            .map(|p| p.slug)
            .collect();
        // Likewise the files a data ref holds: git does not know them, the instances do.
        let ref_files = match crate::data_refs::ref_files(&cfg) {
            Ok(files) => files,
            Err(why) => {
                eprintln!("BLOCKED: {why}");
                return ExitCode::FAILURE;
            },
        };

        // The registry gate, on the lint path only, before the lints that read it.
        //
        // A lint handed a registry that is lying reports about the lie rather than
        // about the repository, so the shape of the data is settled first and this
        // returns rather than falling through. The pre-commit hook invokes
        // `--lint-only --commit`, which is the path that until 2026-08-22 ran no
        // registry validation at all.
        //
        // `if lint_only` is load-bearing and is not a shortcut. A generation run
        // reaches its own call further down, and it must not return early: the
        // ordering comment above `render_all` says documents are generated even
        // when the registry is known to be lying, because the dangling-reference
        // scan reads the OUTPUT. An unconditional gate here writes no documents, so
        // one duplicate slug hides every dangling reference in the repository. That
        // is what the first version of this did.
        //
        // Two finding kinds this is weaker on than a generation run, both because
        // resolution has not run. Enumerated rather than summarised, because the
        // first version claimed there was one and the claim was false.
        //
        //   - Reference cycles. Nothing has resolved, so nothing detected a loop.
        //   - Any reference-bearing field holding a `{{ }}` template. `resolve_data`
        //     maps every field of every row through `resolve_once`, and
        //     `validate_provenance` selects fields by declared type, so on a
        //     generation run the validator sees the substituted text and here it
        //     sees the template. It reads `{{ pathof(seed` as a root name and
        //     reports `unknown-provenance-root`, which is a false positive rather
        //     than a weaker check.
        if lint_only {
            let registry_errors = mockspace_lint_rules::timing::time("phase:registry-gate", || {
                registry_gate(&cfg, lint_registry, &lint_text, &[], mode)
            });
            if registry_errors > 0 {
                eprintln!("registry check failed: {registry_errors} error(s)");
                return ExitCode::FAILURE;
            }
        }

        let project = lint::Linted::of(&cfg, &crates, pack);
        let run = lint::Run {
            mode,
            scope: None,
            doc_only,
            registry: &lint_registry_view,
            canon_paths: &cfg.canon_paths,
            open_panels: &open_panels,
            ref_files: &ref_files,
        };

        match scope_arg {
            Some("") => {
                eprintln!(
                    "error: --scope requires a value (use 'infra' for infrastructure-only commits)"
                );
                return ExitCode::FAILURE;
            },
            Some("infra") => {
                // No crate lints, and the repo lints still run. They are about
                // repository state rather than about any crate, and an
                // infrastructure-only commit is exactly the shape that touches the
                // things they guard: the canon, the config, the design documents,
                // the registry. Printing a line and running nothing made them
                // inert on the commits that matter most, which is the failure the
                // `RepoLint` trait was introduced to end and this quietly
                // reintroduced.
                eprintln!("  scope: infra (repo lints only)");
                let empty: Vec<String> = Vec::new();
                let violations = lint::run_lints(&project, &lint::Run {
                    scope: Some(&empty),
                    ..run
                });
                if violations > 0 {
                    eprintln!("lint check failed: {violations} violation(s)");
                    return ExitCode::FAILURE;
                }
                eprintln!("  all repo lints passed");
            },
            Some(crate_list) => {
                let names: Vec<String> = crate_list
                    .split(',')
                    .filter(|c| !c.is_empty())
                    .map(String::from)
                    .collect();
                if doc_only {
                    eprintln!(
                        "  scoped to: {} (doc-only: source lints skipped; cross-crate lints read every crate)",
                        names.join(", ")
                    );
                } else {
                    eprintln!(
                        "  scoped to: {} (cross-crate lints read every crate)",
                        names.join(", ")
                    );
                }
                let violations = lint::run_lints(&project, &lint::Run {
                    scope: Some(&names),
                    ..run
                });
                if violations > 0 {
                    eprintln!("lint check failed: {violations} violation(s)");
                    return ExitCode::FAILURE;
                }
                eprintln!("  all lints passed");
            },
            None => {
                let violations = lint::run_lints(&project, &run);
                if violations > 0 {
                    eprintln!("lint check failed: {violations} violation(s)");
                    return ExitCode::FAILURE;
                }
                eprintln!("  all lints passed");
            },
        }
    } else {
        eprintln!("--- generate-only mode, skipping lints ---");
    }

    if lint_only {
        eprintln!("--- lint-only mode, skipping generation ---");
        return ExitCode::SUCCESS;
    }

    // --- Dylib module loading check ---
    if is_infra_only || workspace_nuked || generate_only {
        eprintln!(
            "--- dylib check skipped ({}) ---",
            if workspace_nuked {
                "nuked"
            } else if generate_only {
                "generate-only"
            } else {
                "infra-only"
            }
        );
    } else if !cfg.module_crates.is_empty() {
        eprintln!("--- checking dylib modules ---");
        let build_status = cargo_gate::cargo(&cfg.mock_dir, &["build", "--lib"])
            .status()
            .expect("failed to run cargo build");

        if !build_status.success() {
            eprintln!("cargo build failed");
            return ExitCode::FAILURE;
        }

        let dylib_failures = dylib_check::check_module_dylibs(&cfg);
        if dylib_failures > 0 {
            eprintln!("dylib check failed: {dylib_failures} module(s) broken");
            return ExitCode::FAILURE;
        }
        eprintln!("  all dylib modules ok");
    }

    // --- Clean docs/ top-level files ---
    // A repo generating for the first time has no docs/ yet, and every write
    // below targets it. Create it up front rather than panicking on the first
    // one.
    render_design::ensure_docs_dir(&cfg);

    // The placeholder vocabulary is identical for every template in a run and
    // some of it scans the mock tree, so compute it once here.
    let placeholders = render_design::Placeholders::compute(&crates, &cfg);
    // **The sweep of stale documents happens AFTER generation, not before.**
    //
    // It used to run here, deleting every top-level file in `docs/` before a
    // line was written. That defeated `write_generated`'s timestamp skip
    // completely and silently: the skip compares against the previous version
    // on disk, and there was never one, so every run rewrote all sixteen
    // documents with nothing but a new `Generated at:` and left the consumer's
    // tree dirty. `write_generated`'s own docs say a run must be safe on a
    // clean tree, and the SVG path twenty lines below already snapshots for
    // exactly this reason, on one file.
    //
    // Sweeping afterwards keeps what the clean was actually for, a document
    // that is no longer generated, and takes nothing that is.
    let mut generated: Vec<PathBuf> = Vec::new();

    // --- Dependency graph ---
    eprintln!("--- generating dependency graph ---");
    let dot_header = render_design::generation_header_dot(&cfg);
    let dot_body = render::generate_dot(&crates, &cfg);
    let dot = format!("{dot_header}{dot_body}");

    let dot_path = cfg
        .docs_dir
        .join(render_design::ordered_doc_name("STRUCTURE.GRAPH.dot", &cfg));
    render_design::write_generated(&dot_path, &dot);
    generated.push(dot_path.clone());
    eprintln!("  {}", dot_path.display());
    let graph_staging = crate::build_dir::ensure_under_target(&cfg.mock_dir, &["graph-staging"]);

    // Generate PNG and SVG from DOT
    for (ext, extra) in [("png", vec!["-Gdpi=150"]), ("svg", vec![])] {
        let out = cfg.docs_dir.join(render_design::ordered_doc_name(
            &format!("STRUCTURE.GRAPH.{ext}"),
            &cfg,
        ));
        // Both the png and the svg are generated, so both are kept by the
        // sweep at the end. Pushed before the `dot` call rather than after,
        // because a graphviz that is not installed leaves the previous copy in
        // place and the sweep must not take it.
        generated.push(out.clone());
        // The stamp is the DOT text and the picture bytes of the last render that succeeded
        // (`graph_picture`), so a run that wrote a new DOT file and failed to draw it, and a git
        // operation that replaced the tracked picture behind the untracked stamp, each leave a stamp
        // that does not match the files on disk, and the next run draws. `write_generated` may add a
        // header, so the text compared is the file as it now stands.
        let stamp = graph_staging.join(format!("STRUCTURE.GRAPH.{ext}.drawn-from"));
        let written_dot = fs::read_to_string(&dot_path).ok();
        if let Some(now) = written_dot.as_deref()
            && graph_picture::picture_is_current(
                fs::read_to_string(&stamp).ok().as_deref(),
                now,
                fs::read(&out).ok().as_deref(),
            )
        {
            eprintln!("  {} (unchanged)", out.display());
            continue;
        }
        // `dot -o` writes whatever it is given, so it renders to a file under
        // `<mock>/target`, out of `docs/` so that a killed run leaves nothing for
        // the sweep to miss, and the target is replaced only when the bytes
        // differ. Rendering straight to the target moved its mtime on every run, which
        // for the svg was then "restored" by writing it again.
        let staging = graph_staging.join(format!("STRUCTURE.GRAPH.{ext}"));
        let mut cmd = Command::new("dot");
        cmd.arg(format!("-T{ext}"))
            .arg(&dot_path)
            .arg("-o")
            .arg(&staging);
        for a in &extra {
            cmd.arg(a);
        }
        match cmd.status() {
            Ok(s) if s.success() => {
                eprintln!("  {}", out.display());
                // Whether `out` now holds what this render drew: a staging file that could not be
                // read leaves the old picture in place, and a stamp over it would call it current.
                let mut drawn = false;
                if ext == "svg" {
                    if let Ok(svg_content) = fs::read_to_string(&staging) {
                        let svg_header = render_design::generation_header_svg(&cfg);
                        let commented = format!("{svg_header}\n{svg_content}");
                        render_design::write_generated(&out, &commented);
                        drawn = true;
                    }
                } else if let Ok(rendered) = fs::read(&staging) {
                    if fs::read(&out).ok().as_deref() != Some(rendered.as_slice()) {
                        fs::write(&out, rendered)
                            .unwrap_or_else(|e| panic!("failed to write {}: {e}", out.display()));
                    }
                    drawn = true;
                }
                if drawn
                    && let (Ok(dot_now), Ok(picture)) =
                        (fs::read_to_string(&dot_path), fs::read(&out))
                {
                    let _ = fs::write(&stamp, graph_picture::stamp_of(&dot_now, &picture));
                }
            },
            Ok(_) => eprintln!("  dot failed for {ext} (is graphviz installed?)"),
            Err(e) => eprintln!("  dot not found for {ext}: {e}"),
        }
        let _ = fs::remove_file(&staging);
    }

    // --- Bench results documentation (opt in via bench.toml [docgen]) ---
    generated.extend(crate::bench_docs::generate(&cfg));

    // STRUCTURE.md is markdown, so it goes through the same pipeline as every
    // other document rather than being written here. Computed now because it
    // reads the crate graph; rendered below with the rest.
    let structure_md = render_md::generate_structure_md(&crates, &cfg);

    // --- Combined deep-dive document (opt in) ---
    // Each deep dive already renders beside its crate's overview below, which
    // is where a reader looks for it. The combined file repeats that content
    // and grows without bound, so a project asks for it rather than gets it.
    let mut deep_dive_index: Option<String> = None;
    if cfg.deep_dive_index {
        eprintln!("--- generating DESIGN-DEEP-DIVES.md ---");
        // Planned like every other document rather than written here, so it
        // gets the placeholders, the references, and the naming the rest get.
        let deep_dives = render_design::generate_deep_dives_md(&cfg);
        if !deep_dives.is_empty() {
            deep_dive_index = Some(deep_dives);
        }
    }

    // --- Registry ---
    // The run's one load, made before the lints, is what the passthrough templates resolve
    // references against. A project declaring no namespaces has an empty registry and every step
    // below is a no-op.

    // The index is built before ANY reference resolves, including the ones
    // held inside row data. Resolving data against an empty index was the
    // original bug wearing a different hat: a row referencing a crate or
    // another row got a link built by the fallbacks, which name `LAW.md` where
    // the file is `902_LAW.md`.
    //
    // Nothing here needs resolved data: planning reads filenames and namespace
    // keys, so the order has no cycle in it.
    let mut plan = document::plan(&cfg, &crates);
    plan.push(document::Planned::computed(
        document::DocId::root("STRUCTURE.md", &cfg),
        structure_md,
    ));
    if let Some(body) = deep_dive_index {
        plan.push(document::Planned::computed(
            document::DocId::root("DESIGN-DEEP-DIVES.md", &cfg),
            body,
        ));
    }
    let mut cfg = cfg;
    cfg.doc_index = document::DocIndex::build(&plan, &cfg);
    let cfg = cfg;

    // Settle references held inside the data before any document renders, so
    // every consumer of a row sees final values rather than templates.
    let loaded = registry;
    let (registry, cycle_findings) = registry::resolve_data(
        &loaded,
        &cfg.registry_roots,
        &cfg.repo_root,
        &cfg.docs_dir,
        &cfg,
    );

    // Registry findings gate. Every one of these prints `ERROR`, and until
    // 2026-08-22 the command exited 0 anyway, so a dangling reference, a
    // duplicate slug and a fragile line citation were all indistinguishable
    // from a clean registry to anything downstream. The design says duplicate
    // identifier and dangling reference are errors "because both mean the
    // registry is lying"; the code said so in words and not in status.
    //
    // The rule is the one the code already applies when it chooses which word
    // to print: what is reported as ERROR blocks, what is reported as a warning
    // does not. The one reclassification is `registry_scope::verdict`: a finding
    // that is a reference to a row (`GateScope::WhenChanged`) is a warning on a
    // run that does not change the file holding the reference, and an error on
    // one that does. Every other finding is an error on every run.
    let mut registry_errors = 0usize;

    // The schemas an editor reads are generated, so the run that generates writes them and a gate,
    // which `mock check` runs as well, writes nothing.
    let schemas = registry::generate_schemas(&cfg.repo_root, &cfg.mock_dir, &cfg.registry_kinds);
    if schemas > 0 {
        eprintln!("--- generated {schemas} schema files of the registry ---");
    }
    // Printed and counted by one function, shared with the commit gate.
    registry_errors += registry_gate(&cfg, &loaded, &registry, &cycle_findings, mode);

    // --- Every markdown document, through one pipeline ---
    //
    // Planned first, so the index of what will exist is complete before the
    // first reference resolves: a reference from a document written early to
    // one written later is ordinary rather than a special case. Then rendered,
    // in one loop, so a document cannot reach the output having skipped a step
    // because its path forgot one. Both were real, repeatedly.
    // Documents are generated even when the registry is already known to be
    // lying, and the exit below still fails. That ordering is deliberate: the
    // dangling-reference scan reads the *output*, because several paths render
    // documents and two of them silently did not resolve references at all.
    // Returning early here would trade a precise finding for an earlier exit.
    eprintln!("--- generating documents ---");
    let written = document::render_all(&plan, &placeholders, &registry, &cfg);
    generated.extend(written.iter().cloned());

    eprintln!("--- sweeping docs/ ---");
    let swept = document::sweep_retired(&cfg.docs_dir, &generated);
    eprintln!("  swept {swept} document(s) nothing generates any more");
    eprintln!("  generated {} documents", written.len());

    // --- Unresolved references in what was just written ---
    // Scanned from the output rather than checked per path. Several paths
    // generate documents and each resolves references itself; two silently did
    // not, and the symptom was a literal reference in a finished document with
    // nothing saying so. Checking the result catches a path added later that
    // forgets the same thing.
    {
        let mut unresolved: Vec<(String, Vec<String>)> = Vec::new();
        if let Ok(entries) = fs::read_dir(&cfg.docs_dir) {
            let mut files: Vec<_> = entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .filter(|e| e.file_name().to_string_lossy().ends_with(".md"))
                .collect();
            files.sort_by_key(|e| e.file_name());
            for entry in files {
                let Ok(text) = fs::read_to_string(entry.path()) else {
                    continue;
                };
                // Only what the engine wrote, by the marker the sweep reads: a document someone
                // put in the docs directory by hand renders nothing, so a reference in it is
                // its author's text, such as a page teaching the syntax by example.
                if !crate::render_design::is_generated(&text) {
                    continue;
                }
                let found = registry::unresolved_in_generated(&text);
                if !found.is_empty() {
                    unresolved.push((entry.file_name().to_string_lossy().to_string(), found));
                }
            }
        }
        // A reference and a placeholder both survive as literal braces, and only
        // one of them is a lie about the registry. A reference is
        // `root::selector`, so it carries `::`; `{{abi_count}}` is a template
        // placeholder that resolved to nothing because the project has nothing
        // to count, which is an ordinary state for a project with no packages.
        //
        // The first version of this gate did not distinguish them and failed a
        // repo whose own config says "a project with no packages is ordinary",
        // over fifteen placeholders in one document. Found by running it against
        // a real consumer rather than a fixture.
        // A text the standard refuses is still a reference here, so this asks only whether the
        // separator is in it, and no step of it is read.
        let is_reference = |e: &String| e.contains("::");
        let refs_unresolved: usize = unresolved
            .iter()
            .map(|(_, v)| v.iter().filter(|e| is_reference(e)).count())
            .sum();

        if !unresolved.is_empty() {
            let total: usize = unresolved.iter().map(|(_, v)| v.len()).sum();
            // A dangling reference is an error on the design's own rung ("both mean the
            // registry is lying"), but a reference to a row gates the run that changes the
            // citing file, like a row citing a missing row (`registry_scope`). The citing file
            // is the template the document is generated from; a computed document has none and
            // the finding gates every run.
            //
            // Reported at the output rather than per render path, because several paths
            // generate documents and two of them silently did not resolve references at all.
            let changed = registry_scope::Changed::of_run(mode, &cfg.repo_root);
            let mut findings = Vec::new();
            // Which of them gates which run is `registry_scope::dangling`'s to say.
            let namespaces: std::collections::BTreeSet<&str> =
                cfg.registry_kinds.iter().map(|k| k.name.as_str()).collect();
            for (file, found) in &unresolved {
                let template = plan.iter().find_map(|p| {
                    match &p.source {
                        document::Source::Template(path) if p.id.file_name(&cfg) == *file => {
                            Some(path.clone())
                        },
                        _ => None,
                    }
                });
                let refs: Vec<&str> = found
                    .iter()
                    .filter(|e| is_reference(e))
                    .map(String::as_str)
                    .collect();
                findings.extend(registry_scope::dangling(
                    file,
                    &refs,
                    template.as_deref(),
                    &namespaces,
                ));
            }
            let (gated, _) = registry_scope::report(findings, &changed);
            registry_errors += gated;
            if total > refs_unresolved {
                eprintln!(
                    "  warning: {} placeholder(s) rendered literally in {} document(s). Not \
                     references, so not gated: a project with nothing to substitute is ordinary.",
                    total - refs_unresolved,
                    unresolved.len()
                );
            }
        }
    }

    // --- Agent rules and skills ---
    eprintln!("--- generating agent rules ---");
    let agent_count = render_agent::generate_agent_rules(&crates, &cfg, &registry, pack);
    eprintln!("  generated {agent_count} agent files");

    if registry_errors > 0 {
        eprintln!(
            "\nregistry: {registry_errors} error(s). A reference that does not resolve, or an \
             identifier declared twice, means the registry is lying about what it holds."
        );
        return ExitCode::FAILURE;
    }

    // --- Generated files merge without conflict ---
    // The documents directory is attached to the driver `ensure_gate` registered,
    // by one line that does not depend on what was generated, so a merge touching
    // a generated file reports no conflict; the regeneration above is what makes
    // keeping ours correct. Whether a run is allowed to put them in a commit is
    // the caller's flag.
    if let Err(what) = bootstrap::finish_generation(
        &cfg.repo_root,
        &bootstrap::Attributed {
            docs_dir:     &cfg.docs_dir,
            registry_dir: &cfg.mock_dir.join("registry"),
            history_dir:  &crate::suite::history::History::dir(&cfg.mock_dir),
            append_lines: &bootstrap::append_attribute_lines(
                &cfg.repo_root,
                &cfg.src_dirs,
                &cfg.append_only,
            ),
            lockfiles:    &bootstrap::lockfile_paths(&cfg.repo_root, &cfg.mock_dir, &cfg.lockfiles),
        },
        &generated,
        commit_regenerated,
        stage_generated,
    ) {
        eprintln!("error: {what}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(rest: &[&str]) -> Vec<String> {
        std::iter::once("mock".to_string())
            .chain(rest.iter().map(|s| s.to_string()))
            .collect()
    }

    #[test]
    fn a_search_does_not_set_the_gate_up_and_a_check_does() {
        assert!(!sets_the_gate_up(&args(&["search", "a", "word"])));
        assert!(!sets_the_gate_up(&args(&[
            "--dir", "mock", "search", "--rows", "x"
        ])));
        // the hook validation and the explicit pair manage the gate themselves
        assert!(!sets_the_gate_up(&args(&["--lint-only", "--commit"])));
        // it needs the hooks the setup writes, in a clone where nothing has run
        assert!(sets_the_gate_up(&args(&["activate"])));
        assert!(!sets_the_gate_up(&args(&["deactivate"])));
        // control: anything else, the bare run and a word that only has `search` after it, does
        assert!(sets_the_gate_up(&args(&[])));
        // a report asks, and a hook that has a message checked has the gate it belongs to
        assert!(!sets_the_gate_up(&args(&["check"])));
        assert!(!sets_the_gate_up(&args(&["lock", "--help"])));
        assert!(!sets_the_gate_up(&args(&[
            "check-message",
            "--domain",
            "commit-message",
            "--file",
            "m"
        ])));
        assert!(sets_the_gate_up(&args(&["tickets", "search"])));
    }

    #[test]
    fn a_read_only_run_is_a_query_wherever_the_verb_reads_it_as_one() {
        // The verb has a reader of its own for its words, and the launcher cannot ask it.
        for line in [
            &["test", "--read-only"][..],
            &["test", "-p", "a", "--read-only"],
            &["test", "--read-only", "--", "x"],
            &["--dir", "m", "test", "--release", "--read-only"],
            &["test"],
            &["test", "--full"],
            &["test", "--", "--read-only"],
        ] {
            let all = args(line);
            let own = subcommand_args(&all, "test");
            assert_eq!(
                sets_the_gate_up(&all),
                !crate::suite::args::parse(&own).read_only,
                "{line:?}"
            );
        }
    }

    #[test]
    fn a_read_only_run_starts_no_maker_and_only_the_verbs_own_word_makes_one() {
        assert!(!runs_the_makers(&["--read-only"]));
        assert!(!runs_the_makers(&["--release", "--read-only", "--", "x"]));
        // A word after `--` is the test binaries', and a value is its flag's.
        assert!(runs_the_makers(&["--", "--read-only"]));
        assert!(runs_the_makers(&["--target-dir", "--read-only"]));
        assert!(runs_the_makers(&[]));
    }

    #[test]
    fn a_pack_that_will_not_build_ends_the_test_verb_with_four_and_no_other_verb() {
        let four = crate::suite::exit::code(crate::suite::exit::COULD_NOT_RUN);
        assert_eq!(
            could_not_load_the_pack(&args(&["--dir", "mock", "test", "--cheap"])),
            four
        );
        for other in [
            &["--dir", "mock", "check"][..],
            &["--lint-only", "--commit"],
            &["--lint-only", "--strict"],
            &["--dir", "mock", "bench", "test"],
            &["--dir", "mock", "ticket-add", "x"],
            &[],
        ] {
            assert_eq!(
                could_not_load_the_pack(&args(other)),
                ExitCode::FAILURE,
                "{other:?}"
            );
        }
    }

    #[test]
    fn gating_commands_are_not_recovery_commands() {
        // These lint, so a pack that will not build must block them. This is
        // the half that regressed: every one of these ran to a reported pass
        // with the pack absent.
        for cmd in ["check", "lock", "close", "deprecate", "unlock", "archive"] {
            assert!(
                !is_recovery_command(&args(&[cmd])),
                "`{cmd}` gates, so it must not be exempt from the lint-load block"
            );
        }
        // The bare invocation regenerates docs and agent rules, and is the
        // most common way the gate is reached at all.
        assert!(!is_recovery_command(&args(&[])));
        assert!(!is_recovery_command(&args(&["--lint-only", "--commit"])));
    }

    #[test]
    fn recovery_commands_survive_a_broken_pack() {
        // Refusing these would leave a repo with a broken pack no route out,
        // since `clean` and `migrate` are among the ways it gets fixed.
        for cmd in ["clean", "activate", "deactivate", "status", "migrate"] {
            assert!(
                is_recovery_command(&args(&[cmd])),
                "`{cmd}` repairs or inspects, so it must stay usable"
            );
        }
    }

    #[test]
    fn the_data_ref_verbs_that_only_read_or_restore_survive_a_broken_pack() {
        for verb in ["status", "verify", "instantiate", "update", "restore", "trailers", "paired"] {
            assert!(
                is_recovery_command(&args(&["data-refs", verb])),
                "`data-refs {verb}` writes no ref"
            );
        }
        // the control: the one that writes the ref and pushes it gates like everything else
        assert!(!is_recovery_command(&args(&["data-refs", "commit"])));
    }

    #[test]
    fn a_flag_value_is_not_read_as_a_recovery_command() {
        // `--scope status` names a crate, not the `status` subcommand. The
        // check skips argv[0] but not flag values, so this pins the shape a
        // future reader would otherwise have to rediscover.
        let a = args(&["--dir", "clean"]);
        assert!(
            is_recovery_command(&a),
            "documenting current behaviour: a flag value that spells a \
             recovery command is read as one. If this ever tightens, the \
             tightening is the fix, not this assertion."
        );
    }

    #[test]
    fn the_block_message_names_the_cost_and_the_first_cause() {
        let cfg = Config::from_dir(Path::new("/nowhere"));
        let msg = explain_lint_load_failure(&cfg, &"no rules expected `cross_lints`");

        // The cost is the point: a reader who skims must learn that nothing
        // was checked, not merely that something failed.
        assert!(msg.contains("Nothing was checked"), "message: {msg}");
        // The underlying compiler output survives, indented rather than lost.
        assert!(
            msg.contains("no rules expected `cross_lints`"),
            "message: {msg}"
        );
        // The stale-pin cause leads, because it is the one that has happened.
        let stale = msg.find("stopped").expect("stale-branch cause present");
        let key = msg
            .find("package name")
            .expect("key-mismatch cause present");
        assert!(stale < key, "the stale-branch cause should lead: {msg}");
    }

    /// A pack repository cargo cannot read fails the build with nothing to do with two copies of
    /// the lint rules. The message must not list that cause as if it had been seen, and must end
    /// with what cargo wrote, so a reader keeping the last lines of the output reads the 401.
    #[test]
    fn a_report_that_prints_no_two_copies_lists_none() {
        let cfg = Config::from_dir(Path::new("/nowhere"));
        let report = "building the custom-lint cdylib failed; the last lines cargo wrote:\n  \
                      Caused by:\n    failed to receive HTTP 200 response: got 401";
        let msg = explain_lint_load_failure(&cfg, &report);

        assert!(
            !msg.contains("E0308"),
            "a cause nobody printed is listed: {msg}"
        );
        assert!(
            msg.trim_end()
                .ends_with("failed to receive HTTP 200 response: got 401"),
            "the message does not end with what the build reported: {msg}"
        );
    }

    /// The control for the case above: where cargo did print the mismatch, the cause is listed,
    /// with the patch that is meant to prevent it, and running again is not offered as the fix.
    #[test]
    fn the_two_copies_cause_is_listed_where_cargo_printed_it() {
        let cfg = Config::from_dir(Path::new("/nowhere"));
        let report = format!(
            "building the custom-lint cdylib failed; the last lines cargo wrote:\n  \
             error: could not compile `mockspace-lints` (lib)\n{}",
            crate::custom_lints::TWO_COPIES_FOUND
        );
        let msg = explain_lint_load_failure(&cfg, &report);

        assert!(
            msg.contains("E0308"),
            "a cause cargo printed is not listed: {msg}"
        );
        assert!(
            msg.contains("[patch]"),
            "the patch that prevents it is not named: {msg}"
        );
        assert!(
            !msg.to_lowercase().contains("running again"),
            "running again is offered as a fix: {msg}"
        );
        assert!(
            msg.trim_end()
                .ends_with(crate::custom_lints::TWO_COPIES_FOUND),
            "the message does not end with what the build reported: {msg}"
        );
    }

    /// Everything after the subcommand reaches it, flags included.
    ///
    /// The regression: `bench_args` was built from `positional_args`, which
    /// drops every flag so that a flag is never mistaken for a subcommand
    /// name. That made `mock bench test --release` run a debug pass and
    /// report it as a success, and it made the `extra` forwarding in
    /// `cmd_run`, `cmd_report` and `cmd_test` unreachable through the CLI.
    #[test]
    fn a_flag_after_the_subcommand_is_forwarded_to_it() {
        let args = strs(&["mock", "bench", "test", "--release"]);
        assert_eq!(subcommand_args(&args, "bench"), vec!["test", "--release"]);
    }

    /// The control for the test above. Without it, the assertion cannot tell
    /// "flags are forwarded" from "everything is forwarded": a flag belonging
    /// to the tool, written before the subcommand, must NOT reach it.
    #[test]
    fn a_flag_before_the_subcommand_is_the_tools_and_is_not_forwarded() {
        let args = strs(&["mock", "--strict", "bench", "test"]);
        assert_eq!(subcommand_args(&args, "bench"), vec!["test"]);
    }

    /// A value-taking global is consumed wherever it sits, and its VALUE must
    /// not leak into the subcommand's argv. A leaked value is worse than a
    /// leaked flag: `--dir /some/path` would hand cargo a bare path argument.
    #[test]
    fn a_value_global_and_its_value_are_consumed_on_both_sides() {
        let before = strs(&["mock", "--dir", "/w/mock", "bench", "test", "--release"]);
        assert_eq!(subcommand_args(&before, "bench"), vec!["test", "--release"]);
        let after = strs(&["mock", "bench", "test", "--dir", "/w/mock", "--release"]);
        assert_eq!(subcommand_args(&after, "bench"), vec!["test", "--release"]);
    }

    /// A subcommand that never appears yields nothing, rather than yielding
    /// the whole command line.
    #[test]
    fn an_absent_subcommand_forwards_nothing() {
        let args = strs(&["mock", "lint", "--strict"]);
        assert!(subcommand_args(&args, "bench").is_empty());
    }

    /// The two lists must genuinely differ, or the fix is cosmetic. This
    /// pins the exact input that used to lose its flag: the positional
    /// filter drops `--release`, `subcommand_args` keeps it.
    #[test]
    fn the_positional_filter_and_the_argument_vector_are_not_the_same_list() {
        let args = strs(&["mock", "bench", "test", "--release"]);
        let positional: Vec<&str> = args
            .iter()
            .skip(1)
            .filter(|a| !a.starts_with('-'))
            .map(String::as_str)
            .collect();
        assert_eq!(
            positional,
            vec!["bench", "test"],
            "the old shape drops the flag"
        );
        let forwarded = subcommand_args(&args, "bench");
        assert!(
            forwarded.contains(&"--release"),
            "the flag must survive: {forwarded:?}"
        );
        assert_ne!(positional.get(1 ..).unwrap_or(&[]), forwarded.as_slice());
    }

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    // -- a tool sharing a name with a builtin is refused before it is ever
    //    reached, rather than inside `tool::run`'s catch-all arm, which can
    //    never see the case: `other` there is never one of the sixteen names
    //    a literal arm or `help::is_help_request` already claimed. ----------

    struct NamedTool(&'static str);
    impl mockspace_lint_rules::tool::Tool for NamedTool {
        fn name(&self) -> &'static str {
            self.0
        }

        fn description(&self) -> &'static str {
            "a probe tool"
        }

        fn purpose(&self) -> mockspace_lint_rules::tool::Purpose {
            mockspace_lint_rules::tool::Purpose::Check(
                mockspace_lint_rules::tool::NotALint::NoFailingCase,
            )
        }

        fn run(
            &self,
            _ctx: &mockspace_lint_rules::tool::ToolContext<'_>,
        ) -> mockspace_lint_rules::tool::ToolReport {
            mockspace_lint_rules::tool::ToolReport::reported("", 1)
        }
    }

    fn pack_with(names: &[&'static str]) -> LintPack {
        let mut pack = LintPack::default();
        for n in names {
            pack.tools.push(Box::new(NamedTool(n)));
        }
        pack
    }

    #[test]
    fn a_tool_named_after_a_builtin_is_shadowed() {
        // The case that must fail: without the check this returns `false`,
        // `check` reaches its literal match arm every time, and the tool at
        // `mock/tools/check/` is silently unreachable forever.
        let pack = pack_with(&["check"]);
        assert!(tool_is_shadowed_by_a_builtin("check", &pack));
    }

    /// A `<mock>` holding one tool directory, named, with nothing built.
    fn mock_with_tool_dir(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let mock = tmp.path().join("mock");
        let c = mock.join("tools").join(name);
        std::fs::create_dir_all(c.join("src")).unwrap();
        std::fs::write(
            c.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\n"),
        )
        .unwrap();
        (tmp, mock)
    }

    #[test]
    fn a_pack_tool_with_no_directory_of_its_own_is_still_reachable() {
        // The defect this closes, and it is the whole point of a pack shipping
        // a tool: the consumer has no directory for it, by design, because not
        // needing one is why the pack ships it.
        //
        // Before this, the name resolved off the filesystem alone, so
        // `mock tools` listed the tool off the pack and `mock <name>` said it
        // was not a subcommand. The one consumer where it appeared to work was
        // one that still had its own copy of the same name, which is exactly
        // the copy adopting a pack deletes, so the check passed in the only
        // arrangement that made it meaningless.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let mock = tmp.path().join("mock");
        std::fs::create_dir_all(&mock).unwrap();
        let pack = pack_with(&["coverage"]);
        assert!(
            dispatchable_tool_names(&mock, &pack).contains(&"coverage".to_string()),
            "a pack tool is reachable with no `<mock>/tools/` at all"
        );
    }

    #[test]
    fn control_a_directory_tool_with_no_pack_entry_is_still_reachable() {
        // The half that already worked, pinned so widening the set cannot drop
        // it. Without this arm an implementation reading only the pack would
        // satisfy the arm above and break every repository-local tool.
        let (_t, mock) = mock_with_tool_dir("rounding-vocabulary");
        let empty = LintPack::default();
        assert_eq!(dispatchable_tool_names(&mock, &empty), vec![
            "rounding-vocabulary".to_string()
        ]);
    }

    #[test]
    fn control_neither_source_invents_a_name() {
        // The vacuity control. An implementation returning some fixed list, or
        // one that never returned empty, would pass both arms above.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let empty = LintPack::default();
        assert_eq!(
            dispatchable_tool_names(tmp.path(), &empty),
            Vec::<String>::new(),
            "no directories and no pack means no tool names"
        );
    }

    #[test]
    fn a_name_both_sources_carry_is_listed_once() {
        // The transitional state every adoption passes through: the pack ships
        // it and the consumer has not deleted its copy yet. That collision is
        // refused elsewhere, loudly, by name. What this pins is that the name
        // list a reader is shown does not print it twice, since a duplicate
        // there reads as two different tools rather than as one conflict.
        let (_t, mock) = mock_with_tool_dir("coverage");
        let pack = pack_with(&["coverage"]);
        assert_eq!(dispatchable_tool_names(&mock, &pack), vec![
            "coverage".to_string()
        ]);
    }

    #[test]
    fn help_itself_is_a_shadowing_name_too() {
        // A fact about the predicate's own logic, not about the real dispatch
        // path: `mock help` is intercepted at `help::is_help_request`, before
        // this function is ever reached (tracked with a `FIXME` there), so a
        // tool named `help` is shadowed in practice by a route this test does
        // not exercise. What this pins is that the predicate itself does not
        // special-case "help" as though it were an ordinary tool name; if the
        // real interception is ever relocated, the predicate is already
        // correct for the case it would then need to cover.
        let pack = pack_with(&["help"]);
        assert!(tool_is_shadowed_by_a_builtin("help", &pack));
    }

    #[test]
    fn an_ordinary_tool_name_is_not_shadowed() {
        // The negative arm. Without it the predicate could return `true` for
        // everything and the test above would still pass.
        let pack = pack_with(&["phrase-search"]);
        assert!(!tool_is_shadowed_by_a_builtin("phrase-search", &pack));
    }

    #[test]
    fn a_builtin_name_with_no_matching_tool_is_not_a_collision() {
        // A collision needs both halves: the name has to be a builtin AND a
        // registered tool. `check` alone, with no tool by that name, is just
        // the ordinary builtin and must not be refused.
        let pack = pack_with(&["phrase-search"]);
        assert!(!tool_is_shadowed_by_a_builtin("check", &pack));
    }
}

/// Whether a state transition should commit the rename it makes.
///
/// Opt-in, and it should not be. Each of these subcommands is one atomic rename
/// whose whole value is that the rename is recorded, and an uncommitted one is
/// worse than merely fragile: a later `git reset` brings the source file back
/// while leaving the target sitting there untracked, so the round is in two
/// phases at once and neither the tool nor the person can tell which is meant.
// FIXME: this wants to be the default and cannot be until the commit path
// changes. `design_round::git::commit_or_suggest` builds the commit with
// `commit-tree` plus `update-ref`, which is plumbing, so it runs no hook and
// honours no `commit.gpgsign`. Verified rather than inferred: a `pre-commit`
// set to `exit 1` does not fire and the resulting object carries no `gpgsig`
// header. That was tolerable while nobody typed the flag. Turned on by default
// it makes every `lock`, `close`, `archive`, `unlock`, `deprecate` and
// `migrate` write an unhooked, unsigned commit to somebody's branch, which is
// the `--no-verify` this project forbids, shipped on by default by the tool
// that enforces the ban.
//
// Two ways out, and the choice is not the agent's: commit through porcelain so
// the hooks and the signature happen, which risks the pre-commit gate refusing
// the very transition that is changing the phase it reads; or keep the
// plumbing and say in the help text and the guide that this path skips both.
fn auto_commit_wanted(args: &[String]) -> bool {
    args.iter().any(|a| a == "--auto-commit")
}

/// The files named by `--take <file>` or `--take=<file>`, in the order given.
fn take_names(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if arg == "--take" {
            if let Some(name) = it.next() {
                out.push(name.clone());
            }
        } else if let Some(name) = arg.strip_prefix("--take=") {
            out.push(name.to_string());
        }
    }
    out
}

#[cfg(test)]
mod take_tests {
    use super::take_names;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn take_reads_both_spellings_in_order_and_nothing_else() {
        assert_eq!(
            take_names(&args(&[
                "mock",
                "close",
                "--take",
                "a.md",
                "--take=b.md",
                "--auto-commit"
            ])),
            vec!["a.md".to_string(), "b.md".to_string()]
        );
        assert!(take_names(&args(&["mock", "close"])).is_empty());
        assert!(
            take_names(&args(&["mock", "close", "--take"])).is_empty(),
            "a --take with no file names nothing"
        );
    }
}

#[cfg(test)]
mod auto_commit_tests {
    use super::auto_commit_wanted;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_transition_does_not_commit_unless_asked() {
        assert!(!auto_commit_wanted(&args(&["mock", "lock"])));
        assert!(auto_commit_wanted(&args(&[
            "mock",
            "lock",
            "--auto-commit"
        ])));
    }

    /// The flag has to be found wherever it sits, since that is how it gets
    /// typed, and it has to be the flag rather than anything that resembles it.
    ///
    /// The second half is the part with teeth. A predicate written as "does not
    /// contain the opt-out" passes this file for every argument on earth that
    /// omits the opt-out, including a typo, which is how the previous version of
    /// this test managed to assert nothing at all while naming a flag its
    /// subject never read.
    #[test]
    fn the_flag_is_found_anywhere_and_nothing_else_stands_in_for_it() {
        assert!(auto_commit_wanted(&args(&[
            "mock",
            "--auto-commit",
            "close"
        ])));
        assert!(auto_commit_wanted(&args(&[
            "mock",
            "close",
            "--strict",
            "--auto-commit"
        ])));
        assert!(!auto_commit_wanted(&args(&["mock", "close", "--strict"])));
        assert!(!auto_commit_wanted(&args(&[
            "mock",
            "close",
            "--auto-comit"
        ])));
        assert!(!auto_commit_wanted(&args(&[
            "mock",
            "close",
            "--no-commit"
        ])));
    }

    /// Catalogued, tracked with the `FIXME` on `auto_commit_wanted`. Committing
    /// by default is the behaviour wanted and cannot ship while the commit path
    /// is `commit-tree` plus `update-ref`, which runs no hook and produces no
    /// signature. Un-ignore this when that path changes; it is the whole of the
    /// behaviour change and it already asserts the intended answer.
    #[test]
    #[ignore = "catalogue: a transition should commit by default, and cannot \
                until the commit path stops bypassing hooks and signing"]
    fn a_transition_commits_unless_told_otherwise() {
        assert!(auto_commit_wanted(&args(&["mock", "lock"])));
        assert!(!auto_commit_wanted(&args(&["mock", "lock", "--no-commit"])));
    }
}

/// Every registry finding, printed, counted, and returned as an error count.
///
/// Extracted so the commit gate and the generation run cannot drift. Until
/// 2026-08-22 this ran only during generation, so `--lint-only`, which is what
/// the pre-commit hook invokes, committed a registry with a missing required
/// field, a duplicate slug or a dangling row reference without a word. The
/// lints that read the registry ran against the lying data and passed.
///
/// `cycles` is what reference resolution found, and the commit gate does not
/// resolve, so it passes an empty slice.
///
/// **Two ways the commit gate differs from a generation run, and both are here
/// because an earlier version of this comment claimed there was one.** It said
/// every other validator reads field text that resolution does not rewrite.
/// `resolve_data` maps *every* field of *every* row through `resolve_once`
/// (`registry/resolve.rs`), so that is false of any field at all.
///
///   - **Reference cycles go undetected**, since nothing resolved.
///   - **A reference-bearing field holding a `{{ }}` template is a false
///     positive.** `validate_provenance` picks fields by declared type, so on a
///     generation run it reads substituted text and here it reads the template,
///     parses `{{ pathof(seed` as a root name, and reports
///     `unknown-provenance-root` against a registry that generates cleanly.
///
/// What makes the second one invisible in this repository's consumer is a
/// property of that consumer's data rather than of this code: one has zero
/// `{{` in any of its rows today. Its `registry-queries` skill teaches writing
/// them in reference fields, so the case is reachable rather than theoretical.
fn registry_gate(
    cfg: &Config,
    registry: &registry::Registry<registry::Closed>,
    view: &registry::TextView,
    cycles: &[registry::RegistryFinding],
    mode: LintMode,
) -> usize {
    if cfg.registry_kinds.iter().next().is_none() {
        return 0;
    }
    let mut errors = 0usize;
    // A finding blocks unless its own `gate` says otherwise. Only a reference to a row is scoped
    // (`GateScope::WhenChanged`): it blocks the run that changes the file holding the citation and
    // is a warning elsewhere. Everything else, duplicate identifiers, cycles, provenance,
    // declarations, values, blocks every run. `registry_scope::report` is the one place that
    // decides it.
    let changed = registry_scope::Changed::of_run(mode, &cfg.repo_root);
    let mut demoted = 0usize;
    eprintln!("--- registry ---");
    eprintln!(
        "  {} rows across {} namespaces",
        view.len(),
        view.kinds().count()
    );
    // What a registry is held to is the registry crate's to say (`registry::check`), so a tool that
    // keeps one without this engine holds it to the same. What is the engine's here: the keys of the
    // config's root, the level an inert key is reported at,
    // and which findings this run blocks on.
    let config_text = std::fs::read_to_string(&cfg.config_path);
    let checked = registry::check(cfg, registry, view, cycles, config_text.as_deref().ok());
    let (gated, warned) = registry_scope::report(checked.findings, &changed);
    errors += gated;
    demoted += warned;
    // A warning by default, and the choice is deliberate under the rule
    // stated above: what prints ERROR blocks, and an inert key does not stop
    // the registry from being correct. It stops the author from knowing their
    // declaration does nothing, which is a different harm and is ended by
    // saying so once per run.
    //
    // Escalating or silencing it is a project's own call, and it is made the
    // ordinary way: naming `registry-config-keys` in `[lints]`, the same as
    // any other lint. This does not go through the general lint dispatch
    // (there is no `Lint` impl here to register), so the severity map is
    // consulted by hand at this one call site; nothing else in `FINDING_KINDS`
    // is wired to it yet.
    let key_severity = cfg
        .lint_overrides
        .base
        .get("registry-config-keys")
        .copied()
        .unwrap_or(Severity::ADVISORY);
    match &config_text {
        Ok(text) => {
            for f in registry::root_unknown_keys(text)
                .into_iter()
                .chain(checked.inert_keys)
            {
                match key_severity.effective(mode) {
                    Level::Pass => {},
                    Level::Info | Level::Warn => {
                        eprintln!(
                            "{}",
                            registry_scope::printed(&f, registry_scope::Verdict::Warning)
                        );
                    },
                    Level::Error => {
                        errors += 1;
                        eprintln!(
                            "{}",
                            registry_scope::printed(&f, registry_scope::Verdict::Error)
                        );
                    },
                }
            }
        },
        Err(e) => {
            // A check that could not run is not a check that passed: the
            // same reasoning an unverifiable shape gets applies here, so
            // absence is reported rather than swallowed.
            eprintln!(
                "  warning: could not read {} to check for unknown config \
                 keys: {e}",
                cfg.config_path.display()
            );
        },
    }
    if demoted > 0 {
        eprintln!(
            "  {demoted} finding(s) reported as warnings: no changed file carries them. They \
             gate the commit that next changes the file they are in."
        );
    }
    errors
}

#[cfg(test)]
mod scoped_tool_tests {
    use super::*;

    fn args(rest: &[&str]) -> Vec<String> {
        std::iter::once("mock".to_string())
            .chain(rest.iter().map(|s| s.to_string()))
            .collect()
    }

    fn tools(names: &[&str]) -> tempfile::TempDir {
        let dir = mockspace_manifest::scratch::tempdir().unwrap();
        for n in names {
            let t = dir.path().join(n);
            std::fs::create_dir_all(&t).unwrap();
            std::fs::write(t.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        }
        dir
    }

    #[test]
    fn a_run_of_a_tool_directory_is_cut_to_that_tool() {
        let t = tools(&["ticket-add", "asset-new"]);
        let a = args(&["ticket-add", "x", "--kind", "task"]);
        assert_eq!(scoped_tool(&a, t.path()), Some("ticket-add"));
        // the name is read past a value global, as the dispatcher reads it
        let b = args(&["--dir", "mock", "asset-new"]);
        assert_eq!(scoped_tool(&b, t.path()), Some("asset-new"));
    }

    #[test]
    fn nothing_that_lints_is_cut() {
        // the controls: a builtin, a name no directory carries, a bare run,
        // and a directory without a manifest are all the whole build
        let t = tools(&["ticket-add"]);
        std::fs::create_dir_all(t.path().join("no-manifest")).unwrap();
        for a in [
            args(&["check"]),
            args(&["unknown-thing"]),
            args(&[]),
            args(&["no-manifest"]),
            args(&["--lint-only", "--commit"]),
        ] {
            assert_eq!(scoped_tool(&a, t.path()), None, "{a:?}");
        }
    }

    #[test]
    fn a_tool_asked_about_is_not_cut() {
        let t = tools(&["gen"]);
        for a in [
            args(&["gen", "--help"]),
            args(&["gen", "-h"]),
            args(&["help", "gen"]),
            args(&["--dir", "mock", "gen", "--help"]),
        ] {
            assert_eq!(scoped_tool(&a, t.path()), None, "{a:?}");
        }
        assert_eq!(scoped_tool(&args(&["gen"]), t.path()), Some("gen"));
    }

    #[test]
    fn a_tool_named_like_a_builtin_is_not_cut() {
        // `tool_is_shadowed_by_a_builtin` reports that one against the whole
        // pack, and it must still see the pack
        let t = tools(&["check"]);
        assert_eq!(scoped_tool(&args(&["check"]), t.path()), None);
    }
}

#[cfg(test)]
mod scoped_tool_law_tests {
    use super::*;

    #[test]
    fn no_builtin_and_no_help_spelling_is_ever_cut_whatever_directory_shadows_it() {
        // The law over every name a builtin answers to, with a tool directory present for each: a sampled
        // `check` would pass a rule that only knew that one.
        let mut names: Vec<&str> = super::super::help::known_commands();
        names.extend(["help", "--help", "-h", "-?"]);
        let dir = mockspace_manifest::scratch::tempdir().unwrap();
        for n in names.iter().filter(|n| !n.starts_with('-')) {
            let t = dir.path().join(n);
            std::fs::create_dir_all(&t).unwrap();
            std::fs::write(t.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        }
        assert!(
            names.len() > 10,
            "the law ran over the builtins, not over nothing"
        );
        for n in &names {
            let a = vec!["mock".to_string(), (*n).to_string()];
            assert_eq!(
                scoped_tool(&a, dir.path()),
                None,
                "`{n}` is a builtin's name"
            );
        }
    }

    #[test]
    fn a_value_flag_names_no_tool_even_with_that_directory_present() {
        // `--scope ticket-add` is a value, not a subcommand, and the run is a lint run.
        let dir = mockspace_manifest::scratch::tempdir().unwrap();
        let t = dir.path().join("ticket-add");
        std::fs::create_dir_all(&t).unwrap();
        std::fs::write(t.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        let a: Vec<String> = ["mock", "--lint-only", "--commit", "--scope", "ticket-add"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(scoped_tool(&a, dir.path()), None);
        // the control: the same directory and name as a subcommand is cut
        let b: Vec<String> = ["mock", "ticket-add"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(scoped_tool(&b, dir.path()), Some("ticket-add"));
    }
}

#[cfg(test)]
mod deny_gate_tests {
    use super::*;
    use crate::deny::Gate;
    use crate::deny::claim::Refuted;

    fn args(rest: &[&str]) -> Vec<String> {
        std::iter::once("mock".to_string())
            .chain(rest.iter().map(|s| s.to_string()))
            .collect()
    }

    #[test]
    fn a_claim_is_read_off_the_arguments_of_a_push_and_no_scope_is_one() {
        // The call site in `run` goes through this function and nothing else, so the
        // decision the engine makes for a push is the one pinned here.
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let of = |rest: &[&str], mode, enabled| deny_gate(&args(rest), mode, enabled, tmp.path());
        let push = LintMode::Push;
        assert_eq!(
            of(
                &["--lint-only", "--strict", "--scope", "infra", "--deps-unchanged"],
                push,
                true
            ),
            Gate::Run(Some(Refuted::NoRange))
        );
        // `--scope infra` alone is what a hook generated before the claim sends for
        // a range that may change a manifest, and what a crate named `infra` gives.
        for rest in [&["--lint-only", "--strict", "--scope", "infra"][..], &[
            "--lint-only",
            "--strict",
        ]] {
            assert_eq!(of(rest, push, true), Gate::Run(None));
        }
        // The claim is the push's: a commit or a build is not for this gate at all,
        // and `deny_check = false` switches it off whatever is claimed.
        assert_eq!(of(&["--deps-unchanged"], LintMode::Commit, true), Gate::Off);
        assert_eq!(of(&["--deps-unchanged"], push, false), Gate::Off);
    }
}
