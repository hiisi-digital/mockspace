//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a run is told: where the rows are, and what in them is a reference, a citation or a stamp.
//!
//! The crate names no tree. Every value that differs from tree to tree is here, with a default
//! that finds nothing of its own, and a key the config does not know is refused by name.

use core::fmt;

use crate::row::Value;
use crate::stamp::DEFAULT_FORMS;
use crate::toml::{value_of, with_toml};

/// A directory of rows and how its files are read.
///
/// It is made by reading a config text or by [`Default`], and holds its fields private, so no
/// value of it holds a directory the reading refused:
///
/// ```compile_fail,E0451
/// let _ = mockspace_facts::Source {
///     under:     "../outside".to_string(),
///     readers:   Vec::new(),
///     extension: String::new(),
///     space:     String::new(),
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    under:     String,
    readers:   Vec<String>,
    extension: String,
    space:     String,
}

impl Source {
    /// A source of the directory `under`, which the reading of a config has already put in its
    /// normal form, or the shape that has a directory of its own has checked.
    pub(crate) const fn new(
        under: String,
        readers: Vec<String>,
        extension: String,
        space: String,
    ) -> Self {
        Self {
            under,
            readers,
            extension,
            space,
        }
    }

    /// The directory, from the root of the run. `.` is the root.
    #[must_use]
    pub fn under(&self) -> &str {
        &self.under
    }

    /// The names of the readers each file is read by, from the readers the run is handed. More
    /// than one is a check that they read the file alike.
    #[must_use]
    pub fn readers(&self) -> &[String] {
        &self.readers
    }

    /// The files read: those whose name ends in `.` and this. Empty takes the files whose name has
    /// no dot.
    #[must_use]
    pub fn extension(&self) -> &str {
        &self.extension
    }

    /// What a reader that files rows under no space of its own calls this source's rows.
    #[must_use]
    pub fn space(&self) -> &str {
        &self.space
    }
}

impl Default for Source {
    fn default() -> Self {
        Self {
            under:     ".".to_string(),
            readers:   vec!["table-file".to_string()],
            extension: "toml".to_string(),
            space:     String::new(),
        }
    }
}

/// A name a rooted reference starts at, and the directory it stands for.
///
/// It is made by reading a config text and holds its fields private:
///
/// ```compile_fail,E0451
/// let _ = mockspace_facts::Root {
///     name:  "docs".to_string(),
///     under: "/etc".to_string(),
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    name:  String,
    under: String,
}

impl Root {
    /// The first name of the reference, as written.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The directory, from the root of the run.
    #[must_use]
    pub fn under(&self) -> &str {
        &self.under
    }
}

/// What both shapes of a tree are read with: where a rooted reference starts, which paths a value
/// cites, what a stamped name looks like and how long a field prints whole.
///
/// It is made by reading a config text or by [`Default`], and holds its fields private, so no
/// value of it holds an `inline_max` of zero or a root the reading refused:
///
/// ```compile_fail,E0451
/// let _ = mockspace_facts::Settings {
///     citation_prefixes: Vec::new(),
///     citation_fields:   Vec::new(),
///     roots:             Vec::new(),
///     stamp_forms:       Vec::new(),
///     inline_max:        0,
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    citation_prefixes: Vec<String>,
    citation_fields:   Vec<String>,
    roots:             Vec<Root>,
    stamp_forms:       Vec<String>,
    inline_max:        usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            citation_prefixes: Vec::new(),
            citation_fields:   Vec::new(),
            roots:             Vec::new(),
            stamp_forms:       DEFAULT_FORMS.iter().map(|f| (*f).to_string()).collect(),
            inline_max:        80,
        }
    }
}

impl Settings {
    /// What a path cited inside a string begins with.
    #[must_use]
    pub fn citation_prefixes(&self) -> &[String] {
        &self.citation_prefixes
    }

    /// The fields whose whole value is a path.
    #[must_use]
    pub fn citation_fields(&self) -> &[String] {
        &self.citation_fields
    }

    /// Where a rooted reference starts.
    #[must_use]
    pub fn roots(&self) -> &[Root] {
        &self.roots
    }

    /// The forms a stamped name takes, tried in order.
    #[must_use]
    pub fn stamp_forms(&self) -> &[String] {
        &self.stamp_forms
    }

    /// The longest value a `field` fact prints whole, a count above zero.
    #[must_use]
    pub const fn inline_max(&self) -> usize {
        self.inline_max
    }

    /// Take `key` where it is one of these settings, and say whether it was.
    ///
    /// # Errors
    ///
    /// A [`ConfigRefusal`] where the key is one of these and its value is not what it holds.
    pub(crate) fn take(&mut self, key: &str, value: &Value) -> Result<bool, ConfigRefusal> {
        match key {
            "citation_prefixes" => self.citation_prefixes = strings(key, value)?,
            "citation_fields" => self.citation_fields = strings(key, value)?,
            "stamp_forms" => self.stamp_forms = strings(key, value)?,
            "inline_max" => {
                let Value::Int(n) = value else { return Err(wrong(key, "an integer")) };
                self.inline_max = usize::try_from(*n)
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or_else(|| wrong(key, "a count above zero"))?;
            },
            "root" => self.roots = tables(key, value, root_of)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// Every setting of a run over a tree read as the header of each table says.
///
/// It is made by reading a config text or by [`Default`], and holds its fields private, so no
/// value of it holds what the reading refuses:
///
/// ```compile_fail,E0451
/// let _ = mockspace_facts::Config {
///     sources:           Vec::new(),
///     identity_fields:   Vec::new(),
///     reference_fields:  Vec::new(),
///     reference_markers: Vec::new(),
///     settings:          mockspace_facts::Settings::default(),
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    sources:           Vec<Source>,
    identity_fields:   Vec<String>,
    reference_fields:  Vec<String>,
    reference_markers: Vec<String>,
    settings:          Settings,
}

impl Config {
    /// The directories read, each with its readers.
    #[must_use]
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }

    /// The fields that name a row, the first one a row has wins.
    #[must_use]
    pub fn identity_fields(&self) -> &[String] {
        &self.identity_fields
    }

    /// The fields whose plain strings are references to the id of a row.
    #[must_use]
    pub fn reference_fields(&self) -> &[String] {
        &self.reference_fields
    }

    /// The words after which a name in a string is a reference to the id of a row.
    #[must_use]
    pub fn reference_markers(&self) -> &[String] {
        &self.reference_markers
    }

    /// What both shapes are read with.
    #[must_use]
    pub const fn settings(&self) -> &Settings {
        &self.settings
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sources:           vec![Source::default()],
            identity_fields:   vec!["id".to_string(), "key".to_string()],
            reference_fields:  Vec::new(),
            reference_markers: Vec::new(),
            settings:          Settings::default(),
        }
    }
}

/// Why a config was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigRefusal(pub String);

impl fmt::Display for ConfigRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Config {
    /// Read a config from TOML text. A key left out keeps its default.
    ///
    /// # Errors
    ///
    /// A [`ConfigRefusal`] naming the key, where the text is no TOML, a key is not one the config
    /// has, or a value is not what its key holds.
    pub fn from_text(text: &str) -> Result<Self, ConfigRefusal> {
        let root = with_toml(text.as_bytes(), value_of).map_err(ConfigRefusal)?;
        let Value::Table(top) = root else {
            return Err(ConfigRefusal("the config is no table".to_string()));
        };
        let mut cfg = Self::default();
        for (key, value) in &top {
            match key.as_str() {
                "identity_fields" => cfg.identity_fields = strings(key, value)?,
                "reference_fields" => cfg.reference_fields = strings(key, value)?,
                "reference_markers" => cfg.reference_markers = strings(key, value)?,
                "source" => cfg.sources = tables(key, value, source)?,
                other => {
                    if !cfg.settings.take(other, value)? {
                        return Err(ConfigRefusal(format!("unknown key `{other}`")));
                    }
                },
            }
        }
        Ok(cfg)
    }
}

pub(crate) fn wrong(key: &str, wants: &str) -> ConfigRefusal {
    ConfigRefusal(format!("`{key}` holds {wants}"))
}

pub(crate) fn strings(key: &str, value: &Value) -> Result<Vec<String>, ConfigRefusal> {
    let Value::Array(items) = value else {
        return Err(wrong(key, "an array of strings"));
    };
    items
        .iter()
        .map(|i| {
            match i {
                Value::Text(s) => Ok(s.clone()),
                _ => Err(wrong(key, "an array of strings")),
            }
        })
        .collect()
}

pub(crate) fn text(key: &str, value: &Value) -> Result<String, ConfigRefusal> {
    match value {
        Value::Text(s) => Ok(s.clone()),
        _ => Err(wrong(key, "a string")),
    }
}

/// How the keys of one table are read into a `T`.
type ReadTable<T> = fn(&[(String, Value)]) -> Result<T, ConfigRefusal>;

fn tables<T>(key: &str, value: &Value, each: ReadTable<T>) -> Result<Vec<T>, ConfigRefusal> {
    let Value::Array(items) = value else {
        return Err(wrong(key, "an array of tables"));
    };
    items
        .iter()
        .map(|i| {
            match i {
                Value::Table(pairs) => each(pairs),
                _ => Err(wrong(key, "an array of tables")),
            }
        })
        .collect()
}

fn source(pairs: &[(String, Value)]) -> Result<Source, ConfigRefusal> {
    let mut out = Source::default();
    for (key, value) in pairs {
        match key.as_str() {
            "under" => out.under = directory("source.under", value)?,
            "readers" => out.readers = strings("source.readers", value)?,
            "extension" => out.extension = text("source.extension", value)?,
            "space" => out.space = text("source.space", value)?,
            other => return Err(ConfigRefusal(format!("unknown key `source.{other}`"))),
        }
    }
    Ok(out)
}

fn root_of(pairs: &[(String, Value)]) -> Result<Root, ConfigRefusal> {
    let (mut name, mut under) = (None, None);
    for (key, value) in pairs {
        match key.as_str() {
            "name" => {
                let given = text("root.name", value)?;
                if given.is_empty() {
                    return Err(ConfigRefusal("`root.name` is empty".to_string()));
                }
                name = Some(given);
            },
            "under" => under = Some(directory("root.under", value)?),
            other => return Err(ConfigRefusal(format!("unknown key `root.{other}`"))),
        }
    }
    match (name, under) {
        (Some(name), Some(under)) => {
            Ok(Root {
                name,
                under,
            })
        },
        _ => {
            Err(ConfigRefusal(
                "a `root` has a `name` and an `under`".to_string(),
            ))
        },
    }
}

/// A directory of the config, from the root of the run, in its normal form: no empty step, no `.`
/// step, `.` where nothing is left. One that is absolute or steps up with `..` is refused, so a
/// run never reads outside its root and no fact carries a `./`.
pub(crate) fn directory(key: &str, value: &Value) -> Result<String, ConfigRefusal> {
    let given = text(key, value)?;
    if given.starts_with('/') {
        return Err(ConfigRefusal(format!("`{key}` is absolute: `{given}`")));
    }
    let mut steps = Vec::new();
    for step in given.split('/').filter(|s| !s.is_empty() && *s != ".") {
        if step == ".." {
            return Err(ConfigRefusal(format!(
                "`{key}` steps out of the root: `{given}`"
            )));
        }
        steps.push(step);
    }
    Ok(if steps.is_empty() { ".".to_string() } else { steps.join("/") })
}
