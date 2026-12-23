//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The test that showed a mutant, and where it is looked for first the next time.
//!
//! The record says which test to ask before the rest, so that one test binary is built in
//! place of all of a crate's. It is never a verdict: the test has to turn red again, and
//! where it does not the whole of the crate's tests are run.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What a test binary is built from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    Lib,
    Test(String),
    Bin(String),
}

impl Target {
    /// The target of a binary nextest names: the package for its library, a proc macro's
    /// with its kind before the name, and `package::name` for an integration test.
    pub fn of_binary(package: &str, id: &str) -> Option<Target> {
        let rest = id.strip_prefix(package)?;
        if rest.is_empty() {
            return Some(Target::Lib);
        }
        let rest = rest.strip_prefix("::")?;
        Some(match rest.split_once('/') {
            None => Target::Test(rest.to_string()),
            Some(("proc-macro", _)) => Target::Lib,
            Some(("bin", name)) => Target::Bin(name.to_string()),
            Some(_) => return None,
        })
    }

    /// The target of the file cargo says it is running, in the two places cargo finds a test
    /// by itself. One a manifest puts elsewhere is not known.
    pub fn of_running(what: &str) -> Option<Target> {
        let file = what.strip_prefix("unittests ").unwrap_or(what);
        if file == "src/lib.rs" {
            return Some(Target::Lib);
        }
        let name = file.strip_prefix("tests/")?;
        let name = name
            .strip_suffix("/main.rs")
            .or_else(|| name.strip_suffix(".rs"))?;
        (!name.contains('/')).then(|| Target::Test(name.to_string()))
    }

    /// The flags that build this one and no other.
    pub fn flags(&self) -> Vec<String> {
        match self {
            Target::Lib => vec!["--lib".to_string()],
            Target::Test(name) => vec!["--test".to_string(), name.clone()],
            Target::Bin(name) => vec!["--bin".to_string(), name.clone()],
        }
    }
}

/// A test, by what its binary is built from and its name in it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Witness {
    pub target: Target,
    pub test:   String,
}

impl fmt::Display for Witness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.target {
            Target::Lib => write!(f, "{} in the library", self.test),
            Target::Test(name) => write!(f, "{} in tests/{name}", self.test),
            Target::Bin(name) => write!(f, "{} in the binary {name}", self.test),
        }
    }
}

/// A test and the features it showed the mutant under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<String>,
    pub witness:  Witness,
}

/// What showed each mutant last, by member and mutant.
#[derive(Debug, Default)]
pub struct Record {
    path: PathBuf,
    of:   BTreeMap<String, BTreeMap<String, Shown>>,
}

impl Record {
    /// The record kept under `state`. One that is not there or does not read is empty, which
    /// costs a run of the whole and nothing else.
    pub fn load(state: &Path) -> Record {
        let path = state.join("mutants-shown.json");
        let of = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Record {
            path,
            of,
        }
    }

    pub fn last(&self, package: &str, mutant: &str) -> Option<&Shown> {
        self.of.get(package)?.get(mutant)
    }

    pub fn note(&mut self, package: &str, mutant: &str, shown: Shown) {
        self.of
            .entry(package.to_string())
            .or_default()
            .insert(mutant.to_string(), shown);
    }

    pub fn save(&self) -> Result<(), String> {
        let text = serde_json::to_string_pretty(&self.of).map_err(|e| e.to_string())?;
        std::fs::write(&self.path, text + "\n")
            .map_err(|e| format!("could not write {}: {e}", self.path.display()))
    }
}

#[cfg(test)]
#[path = "witness_tests.rs"]
mod tests;
