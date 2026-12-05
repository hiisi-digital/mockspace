//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a tree is read as, and the text of a config that says which.
//!
//! A shape is a type, so the one entry reads each tree the way its type says and no setting says it
//! wrong. The text of a config is what says which shape a tree is, and the match on it here is the
//! one branch on shape.

use std::path::Path;

use crate::config::{Config, ConfigRefusal};
use crate::declared::Declared;
use crate::row::{RowReader, Value};
use crate::run::Run;
use crate::toml::{value_of, with_toml};

/// What reads a tree into facts.
pub trait Shape {
    /// The facts of the tree under `root`, read through `readers` where the shape reads files
    /// by readers it is handed. Nothing is written.
    fn facts(&self, root: &Path, readers: &[&dyn RowReader]) -> Run;
}

/// The shape a config text describes.
#[derive(Clone, Debug)]
pub enum Described {
    /// A tree as the header of each table says.
    Today(Config),
    /// A tree whose kinds are declared and whose rows the registry reads.
    Declared(Declared),
}

/// The keys only the shape that reads a header as its kind has.
const TODAY_ONLY: [&str; 4] =
    ["source", "identity_fields", "reference_fields", "reference_markers"];

impl Described {
    /// Read a config text: a top-level table `registry` makes it the declared shape, and its
    /// absence the other.
    ///
    /// # Errors
    ///
    /// A [`ConfigRefusal`] naming the key where the text is no TOML, a key is not one its shape
    /// has, a value is not what its key holds, or a declared text holds a key only the other
    /// shape has.
    pub fn from_text(text: &str) -> Result<Self, ConfigRefusal> {
        let root = with_toml(text.as_bytes(), value_of).map_err(ConfigRefusal)?;
        let Value::Table(top) = &root else {
            return Err(ConfigRefusal("the config is no table".to_string()));
        };
        if !top.iter().any(|(key, _)| key == "registry") {
            return Config::from_text(text).map(Self::Today);
        }
        if let Some((key, _)) = top
            .iter()
            .find(|(key, _)| TODAY_ONLY.contains(&key.as_str()))
        {
            return Err(ConfigRefusal(format!(
                "`{key}` is a key of a tree read as the header of each table says, and this config has a `registry` table"
            )));
        }
        Declared::from_parts(text, top).map(Self::Declared)
    }
}

impl Shape for Described {
    fn facts(&self, root: &Path, readers: &[&dyn RowReader]) -> Run {
        match self {
            Self::Today(config) => config.facts(root, readers),
            Self::Declared(declared) => declared.facts(root, readers),
        }
    }
}
