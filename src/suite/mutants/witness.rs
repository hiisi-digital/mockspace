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
    Example(String),
    Bench(String),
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
            Some(("example", name)) => Target::Example(name.to_string()),
            Some(("bench", name)) => Target::Bench(name.to_string()),
            Some(_) => return None,
        })
    }

    /// The target of an artifact cargo reports, by the kind it gives it and its name.
    pub fn of_kind(kind: &str, name: &str) -> Target {
        let name = name.to_string();
        match kind {
            "test" => Target::Test(name),
            "bin" => Target::Bin(name),
            "example" => Target::Example(name),
            "bench" => Target::Bench(name),
            // `lib` and its forms, a proc macro's among them
            _ => Target::Lib,
        }
    }

    /// The flags that build this one and no other.
    pub fn flags(&self) -> Vec<String> {
        match self {
            Target::Lib => vec!["--lib".to_string()],
            Target::Test(name) => vec!["--test".to_string(), name.clone()],
            Target::Bin(name) => vec!["--bin".to_string(), name.clone()],
            Target::Example(name) => vec!["--example".to_string(), name.clone()],
            Target::Bench(name) => vec!["--bench".to_string(), name.clone()],
        }
    }
}

/// A test, by what its binary is built from and its name in it. One with no name is the whole
/// binary: it has no tests of its own to name, or it ended before it said which had failed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Witness {
    pub target: Target,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test:   Option<String>,
}

impl fmt::Display for Witness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = match &self.target {
            Target::Lib => "the library".to_string(),
            Target::Test(name) => format!("tests/{name}"),
            Target::Bin(name) => format!("the binary {name}"),
            Target::Example(name) => format!("the example {name}"),
            Target::Bench(name) => format!("the bench {name}"),
        };
        match &self.test {
            Some(test) => write!(f, "{test} in {place}"),
            None => f.write_str(&place),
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
