//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The facts of a tree of rows, read and never written.
//!
//! A run takes a root directory and a config, reads the rows of the sources the config names, and
//! prints one line for each thing the tree says: a row, its id, where it is written, each of its
//! fields, each reference and where it points, each citation by path and whether the path is
//! there, each stamped name. The lines are sorted and carry nothing of the run, so the output of
//! two runs over one tree is equal and the output over two trees compares with `diff`.
