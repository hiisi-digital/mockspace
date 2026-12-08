//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The four exit codes of `mock test`, and nothing else ends with them.
//!
//! The readiness report tells the verb's outcomes apart by these and never by a message.

use std::process::ExitCode;

/// Every tree passed or stands.
pub const PASSED: u8 = 0;
/// A tree failed its tests.
pub const FAILED: u8 = 1;
/// There is no tree to test.
pub const NOTHING_TO_TEST: u8 = 3;
/// The verb could not run: the lint pack would not build, a maker tool failed before any tree
/// started, a word was refused before anything started, a tree's cargo or nextest could not be
/// started, or a file a run needs could not be written.
pub const COULD_NOT_RUN: u8 = 4;

/// What the members tree ends with where no member matches the packages the caller asked for: a
/// tree that failed, since what was asked for is not there to test, and never the code of a run
/// with no tree to test, which the verb gives only where it found no tree at all.
pub const NO_MEMBER_MATCHES: u8 = FAILED;

/// The code as an exit status.
pub fn code(of: u8) -> ExitCode {
    ExitCode::from(of)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_codes_differ_pairwise() {
        let all = [PASSED, FAILED, NOTHING_TO_TEST, COULD_NOT_RUN];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1 ..] {
                assert_ne!(a, b);
            }
        }
        assert_eq!(all, [0, 1, 3, 4]);
    }
}
