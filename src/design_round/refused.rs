//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the phase types refuse to compile.
//!
//! Each item is a documentation test that must fail, pinned to the error it fails with, so it
//! fails for the reason it states and not for a missing name or the privacy of a module. The
//! items are private: a documentation test runs on a private item as well, and the library's
//! public surface is the types, not the tests. They run under `cargo test --doc -p mockspace`.

/// `unlock` on a round marked DOC does not compile: only the marks that can be unlocked have it.
///
/// ```compile_fail,E0599
/// use mockspace::design_round::{CheckedTree, Doc, Round, Topic};
///
/// fn unlock_a_round_read_in_doc(round: Round<Doc>, tree: &CheckedTree<Topic>) {
///     let _ = round.unlock(tree);
/// }
/// ```
mod an_unlock_of_a_round_read_in_doc_does_not_compile {}

/// `close` on a round marked DRAFT does not compile: only the round read in CLOSED has it.
///
/// ```compile_fail,E0599
/// use mockspace::design_round::{Draft, Round, SubcmdOpts};
/// use mockspace::config::Config;
///
/// fn close_a_round_read_in_draft(round: Round<Draft>, cfg: &Config, opts: &SubcmdOpts) {
///     let _ = round.close(cfg, opts, &[]);
/// }
/// ```
mod a_close_of_a_round_read_in_draft_does_not_compile {}

/// A plan written out by hand does not compile: its fields are private, and only its check
/// returns one.
///
/// ```compile_fail,E0451
/// use mockspace::design_round::RenamePlan;
///
/// fn a_plan_nothing_checked() -> RenamePlan {
///     RenamePlan {
///         dir:   std::path::PathBuf::new(),
///         moves: Vec::new(),
///     }
/// }
/// ```
mod a_plan_built_by_hand_does_not_compile {}

/// A checked tree written out by hand does not compile: its field is private, and only its check
/// returns one.
///
/// ```compile_fail,E0451
/// use std::marker::PhantomData;
///
/// use mockspace::design_round::{CheckedTree, Topic};
///
/// fn a_tree_nothing_checked() -> CheckedTree<Topic> {
///     CheckedTree {
///         mark: PhantomData,
///     }
/// }
/// ```
mod a_checked_tree_built_by_hand_does_not_compile {}

/// A tree checked for one phase is no tree for a verb that leads to another: the phase is the
/// tree's type, so the lock of a round read in IMPL, which leads to CLOSED, does not take a tree
/// checked for TOPIC.
///
/// ```compile_fail,E0308
/// use mockspace::design_round::{CheckedTree, Impl, Round, Topic};
///
/// fn lock_with_the_tree_of_another_phase(round: Round<Impl>, tree: &CheckedTree<Topic>) {
///     let _ = round.lock(tree);
/// }
/// ```
mod a_tree_checked_for_another_phase_does_not_compile {}

/// A kept plan written out by hand does not compile: its field is private, and only the engine,
/// looking for the plan in a round it read, returns one.
///
/// ```compile_fail,E0451
/// use mockspace::design_round::KeptPlan;
/// use mockspace_lint_rules::changelist_helpers::parse_changelist;
///
/// fn a_plan_nobody_found() -> KeptPlan {
///     KeptPlan {
///         round:      std::path::PathBuf::new(),
///         changelist: parse_changelist("202612010000_changelist.src.md").unwrap(),
///     }
/// }
/// ```
mod a_kept_plan_built_by_hand_does_not_compile {}

/// A round read in TOPIC is deprecated with the plan it kept and no other: the verb takes the plan
/// as a value, so calling it with none does not compile.
///
/// ```compile_fail,E0061
/// use mockspace::design_round::{CheckedTree, Round, Topic};
///
/// fn deprecate_with_no_plan(round: Round<Topic>, tree: &CheckedTree<Topic>) {
///     let _ = round.deprecate(tree);
/// }
/// ```
mod a_topic_deprecated_with_no_plan_does_not_compile {}

/// A renaming verb called without a checked tree does not compile. This holds the signature
/// only: it says the verb takes one, and nothing about what the check refused.
///
/// ```compile_fail,E0061
/// use mockspace::design_round::{Impl, Round};
///
/// fn lock_with_no_tree(round: Round<Impl>) {
///     let _ = round.lock();
/// }
/// ```
mod a_renaming_verb_without_a_checked_tree_does_not_compile {}
