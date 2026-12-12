//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use mockspace_lint_rules::LintPack;

use crate::config::Config;
use crate::{
    Level,
    LintMode,
    Severity,
    bench,
    bootstrap,
    design_round,
    document,
    dylib_check,
    lint,
    parse,
    pdf,
    registry,
    render,
    render_agent,
    render_design,
    render_md,
};

pub(crate) mod cargo_gate;
mod dispatch;
pub(crate) mod edit;
pub(crate) mod escape_hatch;
#[cfg(test)]
mod escape_hatch_move_tests;
mod graph_picture;
pub(crate) mod help;
mod help_for;
mod make_first;
mod message;
#[cfg(test)]
mod message_identity_tests;
pub(crate) use dispatch::*;
mod nuke;
pub(crate) use nuke::*;
mod panel;
pub(crate) mod registry_index;
#[cfg(test)]
mod registry_index_tests;
pub(crate) mod registry_scope;
#[cfg(test)]
mod registry_scope_tests;
mod subcmd;
mod test;
pub(crate) use test::Ran;
pub(crate) mod test_benches;
pub(crate) mod test_lints;
pub(crate) mod test_route;
pub(crate) use subcmd::*;
mod resolve;
pub(crate) mod rows_gate;
mod tool;
mod tool_writes;
pub(crate) use resolve::*;
mod check;
mod check_tests_row;
pub(crate) use check::*;
mod env;
pub(crate) use env::*;
#[cfg(test)]
mod clean_tests;

pub fn run() -> ExitCode {
    run_inner(&LintPack::default())
}

pub fn run_with_custom_lints(pack: LintPack) -> ExitCode {
    run_inner(&pack)
}
