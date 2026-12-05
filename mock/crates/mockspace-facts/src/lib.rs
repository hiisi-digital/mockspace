//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The facts of a tree of rows, read and never written, and the difference of two fact sets.
//!
//! A run takes a root directory and a shape, reads the rows the shape names, and prints one line
//! for each thing the tree says: a row, its id, where it is written, each of its fields, each
//! reference and where it points, each citation by path and whether the path is there, each
//! stamped name. The lines are sorted and carry nothing of the run, so the output of two runs over
//! one tree is equal and the output over two trees compares with `diff`; [`difference`] is that
//! comparison made by program, naming each fact that is gone, new, changed, moved or respelled.

mod config;
mod declared;
mod diff;
mod emit;
mod fact;
mod filerow;
mod resolve;
mod row;
mod run;
mod scan;
mod shape;
mod stamp;
mod table;
mod toml;
mod walk;
pub use config::{Config, ConfigRefusal, Root, Settings, Source};
pub use declared::Declared;
pub use diff::{Difference, NotFacts, difference};
pub use fact::{Fact, Inlined, Kind, digest, inline};
pub use filerow::FileRow;
pub use row::{Loose, Read, Refusal, Row, RowReader, Value};
pub use run::{Run, facts};
pub use shape::{Described, Shape};
pub use stamp::{DEFAULT_FORMS, first_form, stamp_len};
pub use table::TableFile;
