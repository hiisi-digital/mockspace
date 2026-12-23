//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A measure as the results write it, and the measures of one cell.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::core::measure::{self as core_measure, Better, Depends, Measure};

/// A measure as the results write it: its name, its unit, what it depends on
/// and which way is better. Made from a checked [`Measure`], or read back from
/// a record.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Decl {
    /// The measure's name.
    pub name:    String,
    /// Its unit symbol.
    pub unit:    String,
    /// What its values depend on.
    #[serde(serialize_with = "ser_depends", deserialize_with = "de_depends")]
    pub depends: Depends,
    /// Which way is better.
    #[serde(serialize_with = "ser_better", deserialize_with = "de_better")]
    pub better:  Better,
}

impl Decl {
    /// The declaration of a checked measure.
    #[must_use]
    pub fn of(m: &Measure) -> Decl {
        Decl {
            name:    m.name().to_string(),
            unit:    m.unit().to_string(),
            depends: m.depends(),
            better:  m.better(),
        }
    }

    /// Whether the name is the harness's own: `time`, `instructions`, `cycles`.
    #[must_use]
    pub fn is_builtin(&self) -> bool {
        core_measure::BUILTIN.iter().any(|b| b.name() == self.name)
    }
}

/// The measures the harness reads itself, as declarations.
#[must_use]
pub fn builtin_decls() -> Vec<Decl> {
    core_measure::BUILTIN.iter().map(Decl::of).collect()
}

fn ser_depends<S: Serializer>(d: &Depends, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(d.word())
}

fn de_depends<'de, D: Deserializer<'de>>(d: D) -> Result<Depends, D::Error> {
    let w = String::deserialize(d)?;
    Depends::from_word(&w)
        .ok_or_else(|| serde::de::Error::custom(format!("`{w}` is not `machine` or `seed`")))
}

fn ser_better<S: Serializer>(b: &Better, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(b.word())
}

fn de_better<'de, D: Deserializer<'de>>(d: D) -> Result<Better, D::Error> {
    let w = String::deserialize(d)?;
    Better::from_word(&w).ok_or_else(|| {
        serde::de::Error::custom(format!("`{w}` is not `lower`, `higher` or `neither`"))
    })
}

/// The measures of one cell: each name once, with the arms that declare it.
///
/// Two arms that declare one name declare one quantity, so they must agree on
/// its unit, what it depends on and which way is better; a cell where they do
/// not is refused, since a comparison between them would compare two things
/// under one name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Catalogue {
    /// Every measure, by name.
    pub measures: BTreeMap<String, Decl>,
    /// The measures each arm declares, by arm, in its declared order.
    pub arms:     BTreeMap<String, Vec<String>>,
}

impl Catalogue {
    /// Add one arm's declarations, refusing a name declared twice by the arm, a
    /// name of the harness's own, and a name another arm declares otherwise.
    pub fn add(&mut self, arm: &str, decls: &[Decl]) -> Result<(), String> {
        if self.arms.contains_key(arm) {
            return Err(format!(
                "two arms export the name `{arm}`, so their values would merge into one arm; give \
                 each arm its own name"
            ));
        }
        let mut names = Vec::with_capacity(decls.len());
        for d in decls {
            if d.is_builtin() {
                return Err(format!(
                    "arm `{arm}` declares `{}`, which is a measure the harness reads itself",
                    d.name
                ));
            }
            if names.contains(&d.name) {
                return Err(format!("arm `{arm}` declares `{}` twice", d.name));
            }
            if let Some(known) = self.measures.get(&d.name)
                && known != d
            {
                let other = self
                    .arms
                    .iter()
                    .find(|(_, ms)| ms.contains(&d.name))
                    .map(|(a, _)| a.as_str())
                    .unwrap_or("another arm");
                return Err(format!(
                    "arms `{other}` and `{arm}` declare `{}` differently: {} against {}; \
                     one name is one quantity, so give them one declaration or two names",
                    d.name,
                    describe(known),
                    describe(d)
                ));
            }
            names.push(d.name.clone());
        }
        for d in decls {
            self.measures
                .entry(d.name.clone())
                .or_insert_with(|| d.clone());
        }
        self.arms.insert(arm.to_string(), names);
        Ok(())
    }

    /// The declaration of `name`, if any arm declares it.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Decl> {
        self.measures.get(name)
    }

    /// Whether no arm declares anything.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.measures.is_empty()
    }
}

fn describe(d: &Decl) -> String {
    format!(
        "unit `{}`, depends on the {}, {} is better",
        d.unit,
        d.depends.word(),
        d.better.word()
    )
}
