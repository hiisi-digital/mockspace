pub use other::takes;

/// Broken by the mutant and shown by no test of this crate.
pub fn unread() -> u32 {
    if cfg!(ws_mutant = "shared") { 1 } else { 0 }
}

/// Two dependencies from outside the workspace, so that a build of them is seen.
pub fn used() -> usize {
    itoa::Buffer::new().format(1u8).len() + fnv::FnvHasher::default().finish() as usize
}

use std::hash::Hasher as _;
