//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the phase types refuse to compile.
//!
//! Each item is a documentation test that must fail, pinned to the error it fails with, so it
//! fails for the reason it states and not for a missing name or the privacy of a module. They run
//! under `cargo test --doc -p mockspace`.

/// `unlock` on a round marked DOC does not compile: only the marks that can be unlocked have it.
///
/// ```compile_fail,E0599
/// use mockspace::design_round::{CheckedTree, Doc, Round};
///
/// fn unlock_a_round_read_in_doc(round: Round<Doc>, tree: &CheckedTree) {
///     let _ = round.unlock(tree);
/// }
/// ```
pub mod an_unlock_of_a_round_read_in_doc_does_not_compile {}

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
pub mod a_plan_built_by_hand_does_not_compile {}

/// A checked tree written out by hand does not compile: its field is private, and only its check
/// returns one.
///
/// ```compile_fail,E0451
/// use mockspace::design_round::CheckedTree;
///
/// fn a_tree_nothing_checked() -> CheckedTree {
///     CheckedTree {
///         led_to: mockspace_lint_rules::changelist_helpers::Phase::Topic,
///     }
/// }
/// ```
pub mod a_checked_tree_built_by_hand_does_not_compile {}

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
pub mod a_renaming_verb_without_a_checked_tree_does_not_compile {}
