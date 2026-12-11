//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A round read from disk, as a value marked by its phase, and the verbs each phase has.
//!
//! [`ReadRound::read`] reads the phase once and hands the round back as the [`Round`] of that
//! phase's mark. A verb is a method of the marks it applies in, so a verb a phase does not have
//! does not compile. The phase is read at run time, so the command still checks it where it
//! reads. A verb that renames takes a [`CheckedTree`], which only [`CheckedTree::check`] returns,
//! and renames only through a [`RenamePlan`](super::RenamePlan), which only its check returns.

use std::marker::PhantomData;

use super::*;

mod sealed {
    pub trait Sealed {}
}

/// A phase a round is read in. Sealed: the five marks below are all there are.
pub trait Mark: sealed::Sealed {
    /// The phase this mark stands for.
    const PHASE: Phase;
}

macro_rules! marks {
    ($($(#[$doc:meta])* $name:ident => $phase:expr),* $(,)?) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, Copy)]
            pub struct $name;
            impl sealed::Sealed for $name {}
            impl Mark for $name {
                const PHASE: Phase = $phase;
            }
        )*
    };
}

marks! {
    /// No doc changelist is open and none is locked: topics are written here.
    Topic => Phase::Topic,
    /// A doc changelist is open.
    Doc => Phase::Doc,
    /// The doc changelist is locked and no src changelist is open.
    Draft => Phase::SrcPlan,
    /// The doc changelist is locked and a src changelist is open.
    Impl => Phase::Src,
    /// Both changelists are locked.
    Closed => Phase::Done,
}

/// A phase in which `unlock` withdraws the locked design.
pub trait Unlockable: Mark {
    /// Whether the src lock is withdrawn as well, since that lock says the source matches the
    /// design withdrawn.
    const WITHDRAWS_SRC_LOCK: bool;
}

impl Unlockable for Draft {
    const WITHDRAWS_SRC_LOCK: bool = false;
}

impl Unlockable for Impl {
    const WITHDRAWS_SRC_LOCK: bool = false;
}

impl Unlockable for Closed {
    const WITHDRAWS_SRC_LOCK: bool = true;
}

/// A round in the phase `M` stands for. Made only by [`ReadRound::read`].
#[derive(Debug)]
pub struct Round<M: Mark> {
    dir:  PathBuf,
    mark: PhantomData<M>,
}

/// A round read from disk, in whichever phase its changelists give.
#[derive(Debug)]
pub enum ReadRound {
    /// Read in TOPIC.
    Topic(Round<Topic>),
    /// Read in DOC.
    Doc(Round<Doc>),
    /// Read in DRAFT.
    Draft(Round<Draft>),
    /// Read in IMPL.
    Impl(Round<Impl>),
    /// Read in CLOSED.
    Closed(Round<Closed>),
}

impl ReadRound {
    /// The round whose changelists are in `dir`, marked by the phase they give now.
    pub fn read(dir: &Path) -> Self {
        let dir = dir.to_path_buf();
        match changelist_helpers::current_phase(&reading_of(&dir).view(), &dir) {
            Phase::Topic => ReadRound::Topic(Round::at(dir)),
            Phase::Doc => ReadRound::Doc(Round::at(dir)),
            Phase::SrcPlan => ReadRound::Draft(Round::at(dir)),
            Phase::Src => ReadRound::Impl(Round::at(dir)),
            Phase::Done => ReadRound::Closed(Round::at(dir)),
        }
    }

    /// The phase this round was read in.
    pub fn phase(&self) -> Phase {
        match self {
            ReadRound::Topic(_) => Topic::PHASE,
            ReadRound::Doc(_) => Doc::PHASE,
            ReadRound::Draft(_) => Draft::PHASE,
            ReadRound::Impl(_) => Impl::PHASE,
            ReadRound::Closed(_) => Closed::PHASE,
        }
    }

    /// `retire_stubs` of whichever mark this is.
    pub fn retire_stubs(self, tree: &CheckedTree) -> Result<Landed, String> {
        match self {
            ReadRound::Topic(round) => round.retire_stubs(tree),
            ReadRound::Doc(round) => round.retire_stubs(tree),
            ReadRound::Draft(round) => round.retire_stubs(tree),
            ReadRound::Impl(round) => round.retire_stubs(tree),
            ReadRound::Closed(round) => round.retire_stubs(tree),
        }
    }
}

/// The tree of the repository, found fit for a transition at one moment: the check returned, and
/// the tree can change after it. Made only by [`CheckedTree::check`], and every verb that renames
/// takes one.
#[derive(Debug)]
pub struct CheckedTree {
    led_to: Phase,
}

/// What a verb does to the round, which decides what a refusal tells the author to do with a file
/// of the design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// `lock`: the open changelist is frozen.
    Lock,
    /// `deprecate`: the open changelist is withdrawn, or a stub retired.
    Deprecate,
    /// `unlock`: the locked design is withdrawn.
    Unlock,
}

impl CheckedTree {
    /// Check the tree for `act`, made on a round read in `from`, which leads to `led_to`. It
    /// refuses, naming each file, a changelist of the round that differs from `HEAD`, and every
    /// file the three design-round gates would refuse with the round in `led_to`, asked of the
    /// gates themselves. What it tells the author to do with a template says what `act` does to the
    /// design, which the phase led to cannot.
    pub fn check(cfg: &Config, act: Act, from: Phase, led_to: Phase) -> Result<Self, String> {
        if let Some(refusal) = refusal_over(cfg, act, from, led_to)? {
            return Err(refusal);
        }
        Ok(Self {
            led_to,
        })
    }

    /// The phase this tree was checked for.
    pub fn led_to(&self) -> Phase {
        self.led_to
    }

    fn is_for(&self, led_to: Phase) -> Result<(), String> {
        if self.led_to == led_to {
            return Ok(());
        }
        Err(format!(
            "the tree was checked for a transition to {}, not to {}",
            self.led_to.label(),
            led_to.label()
        ))
    }
}

/// One changelist a verb renamed.
#[derive(Debug)]
pub struct Step {
    /// The changelist as it was.
    pub changelist: ParsedChangelist,
    /// Where it went.
    pub made:       RenameResult,
}

impl Step {
    /// The status the changelist has now.
    pub fn status(&self) -> ClStatus {
        ChangelistName::parse(&self.made.new_name)
            .map(|name| name.status())
            .unwrap_or(self.changelist.status)
    }
}

/// What a verb did: the phase it ran in, the phase the round is in now, and each rename in order.
#[derive(Debug)]
pub struct Landed {
    /// The phase the verb ran in.
    pub from:   Phase,
    /// The phase the round reads now.
    pub led_to: Phase,
    /// Each changelist renamed, in the order the renames were made.
    pub steps:  Vec<Step>,
}

impl Landed {
    /// Every path a rename touched, old and new, for the commit.
    pub fn touched(&self) -> Vec<PathBuf> {
        self.steps
            .iter()
            .flat_map(|step| [step.made.old_path.clone(), step.made.new_path.clone()])
            .collect()
    }
}

/// The renames of one verb, planned in order and made together.
struct Moves {
    transition: Transition,
    taken:      Vec<ParsedChangelist>,
}

impl Moves {
    fn over(dir: &Path) -> Self {
        Self {
            transition: Transition::over(dir),
            taken:      Vec::new(),
        }
    }

    fn deprecate(&mut self, cl: &ParsedChangelist) -> Result<(), String> {
        self.transition.deprecate(cl)?;
        self.taken.push(cl.clone());
        Ok(())
    }

    fn lock(&mut self, cl: &ParsedChangelist) -> Result<(), String> {
        self.transition.set(cl, ClStatus::Locked)?;
        self.taken.push(cl.clone());
        Ok(())
    }

    fn run(self, from: Phase, led_to: Phase) -> Result<Landed, String> {
        let renamed = self.transition.run()?;
        let steps = self
            .taken
            .into_iter()
            .zip(renamed)
            .map(|(changelist, made)| {
                Step {
                    changelist,
                    made,
                }
            })
            .collect();
        Ok(Landed {
            from,
            led_to,
            steps,
        })
    }
}

fn changelists(dir: &Path) -> Vec<ParsedChangelist> {
    changelist_helpers::find_changelists(&reading_of(dir).view(), dir)
}

fn the_one(dir: &Path, kind: ClKind, status: ClStatus) -> Option<ParsedChangelist> {
    changelists(dir)
        .into_iter()
        .find(|cl| cl.kind == kind && cl.status == status)
}

fn gone(what: &str, phase: Phase, dir: &Path) -> String {
    format!(
        "phase is {} but the {what} changelist it was read from is gone\n  {} is read twice and changed in between; re-run",
        phase.label(),
        dir.display()
    )
}

/// The active changelists beside a locked one of their kind, split into those that say nothing
/// and those that hold text. Only the first are retired unread.
pub(crate) fn strays_of(dir: &Path) -> (Vec<ParsedChangelist>, Vec<ParsedChangelist>) {
    changelist_helpers::stray_active_changelists(&reading_of(dir).view(), dir)
        .into_iter()
        .partition(|cl| lint_rules::says_nothing(&reading_of(dir).view(), &dir.join(&cl.filename)))
}

/// Refuse a changelist that is a bare title: a lock freezes what it says.
///
/// Here as well as in the `changelist-seal` lint because `--auto-commit` commits the lock without
/// running a hook, so the lint would only ever see the lock once it is history, where it no longer
/// reads it.
fn refuse_an_empty_lock(dir: &Path, cl: &ParsedChangelist) -> Result<(), String> {
    if !lint_rules::says_nothing(&reading_of(dir).view(), &dir.join(&cl.filename)) {
        return Ok(());
    }
    Err(format!(
        "{} holds nothing but a bare title\n  a lock freezes what a changelist says; write it, then lock",
        cl.filename
    ))
}

/// What a renaming verb refuses before anything moves, or `None` where the tree is fit for a
/// transition that leads to `led_to`: a changelist of the round that differs from `HEAD`, since
/// one renamed with an edit in it is what the next commit refuses, and each file the gates
/// `changelist-required`, `changelist-doc-gate` and `changelist-lock` would refuse in `led_to`.
/// Each file is named, and what to do with it depends on whose work it is.
fn refusal_over(
    cfg: &Config,
    act: Act,
    from: Phase,
    led_to: Phase,
) -> Result<Option<String>, String> {
    let refs = crate::data_refs::ref_files(cfg)?;
    let reading = reading_of(&cfg.mock_dir);
    let view = reading.view();
    let differing =
        lint_rules::changelists_differing_from_head(&view, &cfg.mock_dir, &design_rounds_dir(cfg));
    let refused = lint_rules::gate_refusals(&view, &cfg.mock_dir, &cfg.src_dirs, &refs, led_to);
    if differing.is_empty() && refused.is_empty() {
        return Ok(None);
    }
    let mut said = format!(
        "the tree is not fit for a transition to {}, and nothing is moved",
        led_to.label()
    );
    // A changelist unlocked beside the lock of its kind cannot be committed first: the seal lint
    // refuses every commit while the two sit together. It is told how to leave the tree instead.
    let strays: Vec<String> =
        changelist_helpers::stray_active_changelists(&view, &design_rounds_dir(cfg))
            .into_iter()
            .map(|cl| cl.filename)
            .collect();
    let (beside_a_lock, differing): (Vec<_>, Vec<_>) = differing
        .iter()
        .partition(|(file, _)| strays.iter().any(|s| file.rsplit('/').next() == Some(s.as_str())));
    for (file, how) in &beside_a_lock {
        said.push_str(&format!(
            "\n  {file} ({how}) differs from HEAD and is unlocked beside a locked changelist of its kind"
        ));
    }
    if !beside_a_lock.is_empty() {
        said.push_str(
            "\n  changelist-seal refuses every commit while it sits beside the lock, so it cannot be committed first: copy its text aside, remove the file (`rm` where it is untracked, `git rm` and a commit of the removal where it is tracked), run the verb again, and write the text into the changelist of its kind that is opened next",
        );
    }
    for (file, how) in &differing {
        said.push_str(&format!("\n  {file} ({how}) differs from HEAD"));
    }
    if !differing.is_empty() {
        said.push_str(
            "\n  commit the changelist first: one renamed with an edit in it is refused by the next commit",
        );
    }
    let (source, templates): (Vec<_>, Vec<_>) =
        refused.iter().partition(|r| r.file.ends_with(".rs"));
    for r in source.iter().chain(&templates) {
        said.push_str(&format!(
            "\n  {} ({}) is refused by {} in {}",
            r.file,
            r.how,
            r.gate,
            led_to.label()
        ));
    }
    if !source.is_empty() {
        said.push_str(
            "\n  source of a plan that goes on is committed while the phase it is in takes it, or set aside",
        );
    }
    if !templates.is_empty() {
        said.push_str("\n  ");
        said.push_str(template_advice(act, from));
    }
    Ok(Some(said))
}

/// What to do with a doc template the gates refuse, by what `act` does to the design on a round
/// read in `from`:
/// - the lock that ends the doc window leaves the design standing, and the edits are its own, so
///   they are committed in the window it ends;
/// - a verb that withdraws the doc design (`deprecate` in the doc window, `unlock`) leaves edits of
///   a design that is gone, which are set aside or written again in the next doc window;
/// - any other verb leaves the design standing with the doc window closed, where no template is
///   committed: the edits are set aside.
fn template_advice(act: Act, from: Phase) -> &'static str {
    match (act, from) {
        (Act::Lock, Phase::Doc) => {
            "the lock ends the window doc templates can be committed in: commit them, then lock"
        },
        (Act::Deprecate, Phase::Doc) | (Act::Unlock, _) => {
            "template edits of a design being withdrawn are not committed: set aside, or written again in the next doc window"
        },
        _ => {
            "doc templates are committed only in the doc window, which is closed while the locked design stands: set these edits aside"
        },
    }
}

impl<M: Mark> Round<M> {
    fn at(dir: PathBuf) -> Self {
        Self {
            dir,
            mark: PhantomData,
        }
    }

    /// The directory of the round's changelists.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Retire every stub beside a locked changelist of its kind, the phase kept. A stub is a
    /// changelist that is a bare title; one with text is the round's work and is not retired.
    pub fn retire_stubs(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(M::PHASE)?;
        let (stubs, _) = strays_of(&self.dir);
        let mut moves = Moves::over(&self.dir);
        for stub in &stubs {
            moves.deprecate(stub)?;
        }
        moves.run(M::PHASE, M::PHASE)
    }
}

impl<M: Unlockable> Round<M> {
    /// The phase `unlock` leads to.
    pub const UNLOCK_LEADS_TO: Phase = Phase::Topic;

    /// Withdraw the locked design: the doc lock is deprecated, after the doc changelist that sits
    /// beside it, so the lock is the newest of its kind. A src changelist kept in IMPL stays
    /// active; in CLOSED the src lock is deprecated too, after its own stray. The round reads
    /// TOPIC after it.
    pub fn unlock(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(Self::UNLOCK_LEADS_TO)?;
        let cls = changelists(&self.dir);
        let mut moves = Moves::over(&self.dir);
        withdraw_lock_of(&mut moves, &cls, ClKind::Doc)?;
        if M::WITHDRAWS_SRC_LOCK {
            withdraw_lock_of(&mut moves, &cls, ClKind::Src)?;
        }
        moves.run(M::PHASE, Self::UNLOCK_LEADS_TO)
    }
}

/// Deprecate the lock of `kind` and the changelists of its kind that sit beside it, those first.
fn withdraw_lock_of(
    moves: &mut Moves,
    cls: &[ParsedChangelist],
    kind: ClKind,
) -> Result<(), String> {
    let Some(lock) = cls
        .iter()
        .find(|cl| cl.kind == kind && cl.status == ClStatus::Locked)
    else {
        return Ok(());
    };
    for stray in cls
        .iter()
        .filter(|cl| cl.kind == kind && cl.status == ClStatus::Active)
    {
        moves.deprecate(stray)?;
    }
    moves.deprecate(lock)
}

impl Round<Doc> {
    /// The phase `deprecate` leads to.
    pub const DEPRECATE_LEADS_TO: Phase = Phase::Topic;

    /// The phase `lock` leads to: IMPL where a src changelist is kept beside the doc changelist,
    /// DRAFT where there is none.
    pub fn lock_leads_to(&self) -> Phase {
        match the_one(&self.dir, ClKind::Src, ClStatus::Active) {
            Some(_) => Phase::Src,
            None => Phase::SrcPlan,
        }
    }

    /// Lock the doc changelist.
    pub fn lock(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(self.lock_leads_to())?;
        let cl = the_one(&self.dir, ClKind::Doc, ClStatus::Active)
            .ok_or_else(|| gone("doc", Phase::Doc, &self.dir))?;
        refuse_an_empty_lock(&self.dir, &cl)?;
        let mut moves = Moves::over(&self.dir);
        moves.lock(&cl)?;
        moves.run(Phase::Doc, self.lock_leads_to())
    }

    /// Withdraw the open doc changelist, and a src changelist `unlock` kept beside it, since that
    /// plan rests on the design withdrawn.
    pub fn deprecate(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(Self::DEPRECATE_LEADS_TO)?;
        let cl = the_one(&self.dir, ClKind::Doc, ClStatus::Active)
            .ok_or_else(|| gone("doc", Phase::Doc, &self.dir))?;
        let mut moves = Moves::over(&self.dir);
        moves.deprecate(&cl)?;
        if let Some(kept) = the_one(&self.dir, ClKind::Src, ClStatus::Active) {
            moves.deprecate(&kept)?;
        }
        moves.run(Phase::Doc, Self::DEPRECATE_LEADS_TO)
    }
}

impl Round<Impl> {
    /// The phase `deprecate` leads to: the doc changelist stays locked.
    pub const DEPRECATE_LEADS_TO: Phase = Phase::SrcPlan;
    /// The phase `lock` leads to.
    pub const LOCK_LEADS_TO: Phase = Phase::Done;

    /// Lock the src changelist.
    pub fn lock(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(Self::LOCK_LEADS_TO)?;
        let cl = the_one(&self.dir, ClKind::Src, ClStatus::Active)
            .ok_or_else(|| gone("src", Phase::Src, &self.dir))?;
        refuse_an_empty_lock(&self.dir, &cl)?;
        let mut moves = Moves::over(&self.dir);
        moves.lock(&cl)?;
        moves.run(Phase::Src, Self::LOCK_LEADS_TO)
    }

    /// Withdraw the open src changelist; a new one opens IMPL again.
    pub fn deprecate(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(Self::DEPRECATE_LEADS_TO)?;
        let cl = the_one(&self.dir, ClKind::Src, ClStatus::Active)
            .ok_or_else(|| gone("src", Phase::Src, &self.dir))?;
        let mut moves = Moves::over(&self.dir);
        moves.deprecate(&cl)?;
        moves.run(Phase::Src, Self::DEPRECATE_LEADS_TO)
    }
}

impl Round<Topic> {
    /// The phase `deprecate` leads to.
    pub const DEPRECATE_LEADS_TO: Phase = Phase::Topic;

    /// Withdraw a src changelist `unlock` kept, while no doc changelist is open. Refused where
    /// there is none: a round in TOPIC with no kept plan has nothing to deprecate.
    pub fn deprecate(self, tree: &CheckedTree) -> Result<Landed, String> {
        tree.is_for(Self::DEPRECATE_LEADS_TO)?;
        let cl = the_one(&self.dir, ClKind::Src, ClStatus::Active)
            .ok_or_else(|| "no changelist to deprecate (TOPIC phase)".to_string())?;
        let mut moves = Moves::over(&self.dir);
        moves.deprecate(&cl)?;
        moves.run(Phase::Topic, Self::DEPRECATE_LEADS_TO)
    }
}
