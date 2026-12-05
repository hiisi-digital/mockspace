//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binary of the crate, run with arguments.

use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_mockspace-facts");

/// Run the binary with `args`.
pub fn binary(args: &[&str]) -> Output {
    Command::new(BIN).args(args).output().unwrap()
}
