//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `lock`, `deprecate` and `unlock`: each reads the round once, asks the tree for its check,
//! calls the verb its phase has, and says and commits what came of it.

use super::*;

/// The tree checked for a transition that leads to the phase of `M`, or the refusal said.
fn tree_for<M: Mark>(cfg: &Config, act: Act, from: Phase) -> Option<CheckedTree<M>> {
    match CheckedTree::<M>::check(cfg, act, from) {
        Ok(tree) => Some(tree),
        Err(e) => {
            eprintln!("error: {e}");
            None
        },
    }
}

/// What a verb refused or did: the refusal said, or the renames committed or suggested.
fn finish(
    cfg: &Config,
    opts: &SubcmdOpts,
    result: Result<Landed, String>,
    say: impl FnOnce(&Landed) -> String,
) -> ExitCode {
    match result {
        Ok(landed) => {
            let msg = say(&landed);
            commit_or_suggest(cfg, opts, &landed.touched(), &msg);
            ExitCode::SUCCESS
        },
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        },
    }
}

pub fn cmd_lock(cfg: &Config, opts: &SubcmdOpts) -> ExitCode {
    let dr = design_rounds_dir(cfg);
    match ReadRound::read(&dr) {
        ReadRound::Doc(round) => {
            let locked = match round.plan() {
                DocPlan::Kept(plan) => {
                    let Some(tree) = tree_for::<Impl>(cfg, Act::Lock, Phase::Doc) else {
                        return ExitCode::FAILURE;
                    };
                    round.lock_with_plan(plan, &tree)
                },
                DocPlan::None(none) => {
                    let Some(tree) = tree_for::<Draft>(cfg, Act::Lock, Phase::Doc) else {
                        return ExitCode::FAILURE;
                    };
                    round.lock_without_plan(none, &tree)
                },
            };
            finish(cfg, opts, locked, |landed| {
                let made = &landed.steps[0];
                eprintln!(
                    "locked doc changelist: {} → {}",
                    made.changelist.name(),
                    made.made.new_name
                );
                eprintln!("  phase transition: DOC → {}", landed.led_to.label());
                if landed.led_to == Phase::Src {
                    eprintln!(
                        "  the src changelist kept beside it is the plan; implement it, then `cargo mock lock` again"
                    );
                } else {
                    eprintln!("  next: create a src changelist, then `cargo mock lock` again");
                }
                subjects::lock_doc(&made.made.new_name)
            })
        },
        ReadRound::Impl(round) => {
            let Some(tree) = tree_for::<Closed>(cfg, Act::Lock, Phase::Src) else {
                return ExitCode::FAILURE;
            };
            let locked = round.lock(&tree);
            finish(cfg, opts, locked, |landed| {
                let made = &landed.steps[0];
                eprintln!(
                    "locked src changelist: {} → {}",
                    made.changelist.name(),
                    made.made.new_name
                );
                eprintln!("  phase transition: IMPL → CLOSED");
                eprintln!("  next: `cargo mock close` to archive the round");
                subjects::lock_src(&made.made.new_name)
            })
        },
        ReadRound::Topic(_) => {
            eprintln!("error: no changelist to lock (TOPIC phase)");
            eprintln!("  create a doc changelist first");
            ExitCode::FAILURE
        },
        ReadRound::Draft(_) => {
            eprintln!("error: doc CL already locked, no src CL to lock (DRAFT phase)");
            eprintln!("  create a src changelist first");
            ExitCode::FAILURE
        },
        ReadRound::Closed(_) => {
            eprintln!("error: both changelists already locked (CLOSED phase)");
            eprintln!("  use `cargo mock close` to archive the round");
            ExitCode::FAILURE
        },
    }
}

// ---------------------------------------------------------------------------
// deprecate
// ---------------------------------------------------------------------------

/// Say each changelist `landed` deprecated, with what its replacement owes.
fn say_deprecated(landed: &Landed, what: &str) {
    for step in &landed.steps {
        eprintln!(
            "deprecated {what} changelist: {} → {}",
            step.changelist.name(),
            step.made.new_name
        );
        say_what_the_replacement_owes(&step.made.new_path);
    }
}

/// The stubs beside a lock retired from a round read in the phase of `M`, which the round keeps:
/// the check, then the verb, or `None` where the check refused and said so.
fn retire_stubs_of<M: Mark>(cfg: &Config, round: Round<M>) -> Option<Result<Landed, String>> {
    let tree = tree_for::<M>(cfg, Act::Deprecate, M::PHASE)?;
    Some(round.retire_stubs(&tree))
}

pub fn cmd_deprecate(cfg: &Config, opts: &SubcmdOpts) -> ExitCode {
    let dr = design_rounds_dir(cfg);
    let round = ReadRound::read(&dr);

    // A stub beside a locked changelist of its kind is what holds a round open whatever phase it
    // reads as, and it is the one thing `deprecate` is asked to retire there. Only a stub is
    // retired unread. One with text may be the round's live work beside the locks of an earlier
    // round, and renaming it would keep the dead locks and lose the work.
    let (stubs, written) = phase::strays_of(&dr);
    if !written.is_empty() {
        for cl in &written {
            eprintln!(
                "error: {} holds text and sits beside a locked changelist of its kind",
                cl.name()
            );
        }
        eprintln!(
            "  it may be this round's work and the lock an earlier round's, so it is not retired unread"
        );
        eprintln!(
            "  read both; `cargo mock unlock` reopens the round, and says what to do with a changelist not committed yet, or remove the one that is not this round's"
        );
        return ExitCode::FAILURE;
    }
    if !stubs.is_empty() {
        let retired = match round {
            ReadRound::Topic(round) => retire_stubs_of(cfg, round),
            ReadRound::Doc(round) => retire_stubs_of(cfg, round),
            ReadRound::Draft(round) => retire_stubs_of(cfg, round),
            ReadRound::Impl(round) => retire_stubs_of(cfg, round),
            ReadRound::Closed(round) => retire_stubs_of(cfg, round),
        };
        let Some(retired) = retired else {
            return ExitCode::FAILURE;
        };
        return finish(cfg, opts, retired, |landed| {
            for step in &landed.steps {
                eprintln!(
                    "deprecated {} changelist beside a locked one: {} → {}",
                    if step.changelist.name().kind() == ClKind::Doc { "doc" } else { "src" },
                    step.changelist.name(),
                    step.made.new_name
                );
            }
            subjects::deprecate_strays(landed.steps.len())
        });
    }

    match round {
        ReadRound::Doc(round) => {
            let plan = round.plan();
            let Some(tree) = tree_for::<Topic>(cfg, Act::Deprecate, Phase::Doc) else {
                return ExitCode::FAILURE;
            };
            let deprecated = round.deprecate(plan, &tree);
            finish(cfg, opts, deprecated, |landed| {
                for step in &landed.steps {
                    let what =
                        if step.changelist.name().kind() == ClKind::Doc { "doc" } else { "src" };
                    eprintln!(
                        "deprecated {what} changelist: {} → {}",
                        step.changelist.name(),
                        step.made.new_name
                    );
                    say_what_the_replacement_owes(&step.made.new_path);
                }
                eprintln!("  phase transition: DOC → TOPIC");
                eprintln!("  next: create new topic files, then a new changelist");
                subjects::deprecate_doc(
                    &landed.steps[0].changelist.name().file_name(),
                    landed.steps.len() > 1,
                )
            })
        },
        ReadRound::Impl(round) => {
            let Some(tree) = tree_for::<Draft>(cfg, Act::Deprecate, Phase::Src) else {
                return ExitCode::FAILURE;
            };
            let deprecated = round.deprecate(&tree);
            finish(cfg, opts, deprecated, |landed| {
                say_deprecated(landed, "src");
                eprintln!("  the doc changelist stays locked");
                eprintln!("  phase transition: IMPL → DRAFT");
                eprintln!("  next: create a new src changelist, which opens IMPL again");
                subjects::deprecate_src(&landed.steps[0].changelist.name().file_name())
            })
        },
        ReadRound::Topic(round) => {
            // The refusal where there is no plan to withdraw is given where the plan is looked
            // for: with none found there is no verb to call.
            let Some(plan) = round.kept_plan() else {
                eprintln!("error: no changelist to deprecate (TOPIC phase)");
                return ExitCode::FAILURE;
            };
            let Some(tree) = tree_for::<Topic>(cfg, Act::Deprecate, Phase::Topic) else {
                return ExitCode::FAILURE;
            };
            let deprecated = round.deprecate(plan, &tree);
            finish(cfg, opts, deprecated, |landed| {
                say_deprecated(landed, "src");
                eprintln!("  phase transition: TOPIC → TOPIC");
                eprintln!(
                    "  next: write the new doc changelist; a new src changelist follows its lock"
                );
                subjects::deprecate_src(&landed.steps[0].changelist.name().file_name())
            })
        },
        ReadRound::Draft(_) => {
            eprintln!("error: doc CL is locked (DRAFT phase)");
            eprintln!("  use `cargo mock unlock` to withdraw the locked design first");
            ExitCode::FAILURE
        },
        ReadRound::Closed(_) => {
            eprintln!("error: both CLs locked (CLOSED phase)");
            eprintln!("  use `cargo mock unlock` to withdraw the locked design first");
            ExitCode::FAILURE
        },
    }
}

// ---------------------------------------------------------------------------
// unlock
// ---------------------------------------------------------------------------

/// `unlock` of a round in a phase that has it: the warning, the check, the verb.
fn unlock_round<M: Unlockable>(cfg: &Config, round: Round<M>) -> Option<Result<Landed, String>> {
    eprintln!("WARNING: `unlock` withdraws the locked design.");
    eprintln!("  the doc lock is deprecated under the next number and the round returns to TOPIC.");
    if M::WITHDRAWS_SRC_LOCK {
        eprintln!(
            "  the src lock is deprecated as well, since it says the source matches the design withdrawn."
        );
    } else {
        eprintln!(
            "  a src changelist that is open stays as it is, to be kept by the corrected design or deprecated."
        );
    }
    eprintln!(
        "  source changes are NOT reverted; the code under what the correction gives up is taken down by hand."
    );
    eprintln!();
    let tree = tree_for::<Topic>(cfg, Act::Unlock, M::PHASE)?;
    Some(round.unlock(&tree))
}

pub fn cmd_unlock(cfg: &Config, opts: &SubcmdOpts) -> ExitCode {
    let dr = design_rounds_dir(cfg);
    let round = ReadRound::read(&dr);
    let phase = round.phase();
    let unlocked = match round {
        ReadRound::Draft(round) => unlock_round(cfg, round),
        ReadRound::Impl(round) => unlock_round(cfg, round),
        ReadRound::Closed(round) => unlock_round(cfg, round),
        ReadRound::Topic(_) | ReadRound::Doc(_) => {
            eprintln!(
                "error: unlock requires a locked doc CL (current phase: {})",
                phase.label()
            );
            eprintln!("  unlock is only available in DRAFT, IMPL, or CLOSED phases");
            return ExitCode::FAILURE;
        },
    };
    let Some(unlocked) = unlocked else {
        return ExitCode::FAILURE;
    };
    finish(cfg, opts, unlocked, |landed| {
        for step in &landed.steps {
            let what = if step.changelist.name().kind() == ClKind::Doc { "doc" } else { "src" };
            eprintln!(
                "  deprecated {what} CL: {} → {}",
                step.changelist.name(),
                step.made.new_name
            );
            say_what_the_replacement_owes(&step.made.new_path);
        }
        eprintln!();
        eprintln!("  phase transition: {} → TOPIC", landed.from.label());
        eprintln!(
            "  next: add the topics of the correction, then a new doc changelist answering the deprecated one"
        );
        eprintln!(
            "  `lock` then goes to IMPL where a src changelist is kept, and to DRAFT where there is none"
        );
        subjects::unlock_round()
    })
}
