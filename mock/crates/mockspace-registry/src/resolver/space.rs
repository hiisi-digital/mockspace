//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The spaces a registry read, each under its name, and the rule for an id with none.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::typed::{Closed, Origin, Refusal, Registry};

/// A space's name, folded as a name of the standard. Made only by [`SpaceName::of`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpaceName(String);

impl SpaceName {
    /// `name` folded, where the fold makes one name of the standard of it.
    pub fn of(name: &str) -> Option<SpaceName> {
        mockspace_refnames::fold(name).map(|f| SpaceName(f.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SpaceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What an id with no space's name in front means. Held here and read in one function of the
/// resolver, so the rule has one place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize))]
#[serde(rename_all = "kebab-case")]
pub enum PlainIds {
    /// The space the reference is written in.
    #[default]
    WhereWritten,
    /// The space the registry is of, whatever space the reference is written in.
    WhereRead,
}

/// The `[registry.resolve]` table.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize))]
#[serde(default)]
pub struct ResolveDecl {
    pub plain_id: PlainIds,
}

/// Every space a registry read, under its name: the pairing is each space's row for itself. Made
/// only by [`Spaces::check`], so no two spaces share a name and none is named like a kind or a
/// root.
#[derive(Clone, Debug, Default)]
pub struct Spaces {
    names:  BTreeMap<Origin, SpaceName>,
    origin: BTreeMap<SpaceName, Origin>,
}

impl Spaces {
    /// The spaces of `registry`: the one it is of, named `own`, and each it read, under the name
    /// its gatherer gave it; with what is refused of them. A refused space has no name here.
    pub fn check(
        registry: &Registry<Closed>,
        own: Option<&str>,
        roots: &[&str],
    ) -> (Spaces, Vec<Refusal>) {
        let mut origins: BTreeSet<Origin> = registry.origins().cloned().collect();
        origins.insert(Origin::Own);
        let mut spaces = Spaces::default();
        let mut refusals = Vec::new();
        let mut twice: BTreeMap<SpaceName, Vec<Origin>> = BTreeMap::new();
        for origin in origins {
            let written = match &origin {
                Origin::Own => own,
                Origin::Named(n) => Some(n.as_str()),
            };
            let Some(name) = written.and_then(SpaceName::of) else {
                refusals.push(Refusal::UnnamedSpace {
                    origin,
                });
                continue;
            };
            if registry.kinds().get(name.as_str()).is_some() {
                refusals.push(Refusal::SpaceNamedLikeAKind {
                    space: name.0,
                });
                continue;
            }
            if roots
                .iter()
                .any(|r| SpaceName::of(r).as_ref() == Some(&name))
            {
                refusals.push(Refusal::SpaceNamedLikeARoot {
                    space: name.0,
                });
                continue;
            }
            twice.entry(name).or_default().push(origin);
        }
        for (name, origins) in twice {
            if let [one] = origins.as_slice() {
                spaces.names.insert(one.clone(), name.clone());
                spaces.origin.insert(name, one.clone());
            } else {
                refusals.push(Refusal::SpaceNamedTwice {
                    space: name.0,
                    origins,
                });
            }
        }
        (spaces, refusals)
    }

    /// The space named `name`, folded, where one stands under it.
    pub fn named(&self, name: &str) -> Option<&Origin> {
        SpaceName::of(name).and_then(|n| self.origin.get(&n))
    }

    /// The name `origin` stands under, where it was not refused.
    pub fn name_of(&self, origin: &Origin) -> Option<&SpaceName> {
        self.names.get(origin)
    }

    /// Every space that stands, with its name, in the order of its origin.
    pub fn iter(&self) -> impl Iterator<Item = (&Origin, &SpaceName)> {
        self.names.iter()
    }
}
