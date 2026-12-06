//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one resolver of every id, over a closed registry and the spaces it read.
//!
//! What does not build, each guarantee with its refusal.
//!
//! An id is made only by the standard's read: its names are private.
//!
//! ```compile_fail,E0451
//! use mockspace_registry::resolver::IdPath;
//! let id = IdPath { names: vec!["Not A Name".to_string()] };
//! ```
//!
//! The spaces are made only by their check, so none is named twice or like a kind.
//!
//! ```compile_fail,E0451
//! use mockspace_registry::resolver::Spaces;
//! let spaces = Spaces { names: Default::default(), origin: Default::default() };
//! ```
//!
//! The controls, each building what the refusals above refuse.
//!
//! ```
//! use mockspace_registry::resolver::{IdPath, Spaces};
//! use mockspace_registry::typed::{Kinds, Registry};
//! let id = IdPath::parse("ikiuni-renderer::a_row").unwrap();
//! assert_eq!(id.to_string(), "ikiuni_renderer::a_row");
//! let closed = Registry::new(Kinds::from_layers(&[]).0).close();
//! let (spaces, refused) = Spaces::check(&closed, Some("here"), &[]);
//! assert!(refused.is_empty());
//! assert_eq!(spaces.iter().count(), 1);
//! ```

use std::collections::BTreeMap;

use crate::RegistryEnv;
use crate::refpath::NotAReference;
use crate::typed::{Closed, Origin, Refusal, Registry, Resolved, RowId, RowRef, Value, fold_name};

mod answer;
mod citing;
mod computed;
#[cfg(any(test, feature = "test-support"))]
pub mod contract;
mod id;
mod space;

pub use computed::Computed;
pub use id::IdPath;
pub use space::{SpaceName, Spaces};

/// What an id answers.
#[derive(Clone, Debug)]
pub enum Target<'r> {
    /// A space's own row.
    Space(Origin),
    Row(RowRef<'r>),
    /// A row and the name of one of its fields.
    Field(RowRef<'r>, String),
    /// The rows citing a row, `refsto`'s answer.
    Citing(Vec<Citing<'r>>),
}

/// A row citing another, and the field it cites in.
#[derive(Clone, Debug)]
pub struct Citing<'r> {
    pub row:   RowRef<'r>,
    pub field: String,
}

/// Why an id answers nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum Miss {
    /// The standard refuses the text, or it is no path of names.
    NotAnId(NotAReference),
    /// The first name, or the name after a space, is no space and no kind of this registry.
    NothingNamed(String),
    /// A space read by another names a space other than itself.
    CrossesSpaces {
        from: Origin,
        to:   Origin,
    },
    /// No row stands under the id.
    NoRow(String),
    /// `refsto`'s argument, which answers a space or a field of a row and no row.
    NotARow(String),
    /// A rule over the whole set withheld the id, a second row of it among them.
    Withheld(RowId),
    /// A field the kind declares internal, which no document shows.
    FieldWithheld {
        row:   RowId,
        field: String,
    },
    /// A name after the key that is no field of the kind, or more than one.
    NoField {
        row:   RowId,
        field: String,
    },
}

/// What every resolver does, and what the suite holds each to.
pub trait Resolve<'r> {
    /// What `text`, written in the space `from`, answers.
    ///
    /// # Errors
    ///
    /// The [`Miss`] saying why it answers nothing.
    fn resolve(&self, from: &Origin, text: &str) -> Result<Target<'r>, Miss>;
    /// `row`'s fields, each expression answered and typed against its field.
    ///
    /// # Errors
    ///
    /// Every refusal met; a row with any gives no fields.
    fn answer(&self, row: RowRef<'r>) -> Result<BTreeMap<String, Value<Resolved>>, Vec<Refusal>>;
    /// What was refused of the spaces when the resolver was made.
    fn refusals(&self) -> &[Refusal];
}

/// The one resolver of every id.
#[derive(Debug)]
pub struct Resolver<'r> {
    registry: &'r Registry<Closed>,
    spaces:   Spaces,
    refused:  Vec<Refusal>,
    citing:   BTreeMap<RowId, Vec<(RowId, String)>>,
}

impl<'r> Resolver<'r> {
    /// The resolver of `registry`, the space it is of named `own`, and `roots` the citation roots
    /// no space may be named like.
    pub fn new(registry: &'r Registry<Closed>, own: Option<&str>, roots: &[&str]) -> Resolver<'r> {
        let (spaces, refused) = Spaces::check(registry, own, roots);
        let mut made = Resolver {
            registry,
            spaces,
            refused,
            citing: BTreeMap::new(),
        };
        made.citing = citing::edges(&made);
        made
    }

    /// The resolver of `registry` with the name and the roots `env` gives.
    pub fn for_env(registry: &'r Registry<Closed>, env: &dyn RegistryEnv) -> Resolver<'r> {
        let roots: Vec<&str> = env.roots().keys().map(String::as_str).collect();
        Resolver::new(registry, env.space(), &roots)
    }

    pub const fn spaces(&self) -> &Spaces {
        &self.spaces
    }

    pub const fn registry(&self) -> &'r Registry<Closed> {
        self.registry
    }

    /// What `text`, written in the space `from`, answers. A plain id, one with no space's name in
    /// front, names the space it is written in.
    ///
    /// # Errors
    ///
    /// The [`Miss`] saying why it answers nothing.
    pub fn resolve(&self, from: &Origin, text: &str) -> Result<Target<'r>, Miss> {
        if let Some(argument) = crate::refpath::operation(text.trim(), "refsto") {
            return match self.resolve(from, argument)? {
                Target::Row(row) => Ok(Target::Citing(self.citing_of(from, row.id()))),
                _ => Err(Miss::NotARow(argument.to_string())),
            };
        }
        let id = IdPath::parse(text).map_err(Miss::NotAnId)?;
        let names = id.names();
        let (space, rest) = match self.spaces.named(&names[0]) {
            Some(to) => {
                if matches!(from, Origin::Named(_)) && to != from {
                    return Err(Miss::CrossesSpaces {
                        from: from.clone(),
                        to:   to.clone(),
                    });
                }
                if names.len() == 1 {
                    return Ok(Target::Space(to.clone()));
                }
                (to.clone(), &names[1 ..])
            },
            None => (from.clone(), names),
        };
        let kinds = self.registry.kinds();
        let (row, after) = locate(
            kinds,
            &space,
            rest,
            &id.to_string(),
            |kind, key| self.registry.row_of(&space, kind, key),
            |id| self.registry.withheld().any(|w| w == id),
        )?;
        let declared = kinds
            .get(row.id().kind())
            .ok_or_else(|| Miss::NothingNamed(rest[0].clone()))?;
        match after {
            [] => Ok(Target::Row(row)),
            [field] => {
                match declared.field(field).map(|f| f.visibility) {
                    Some(crate::FieldVisibility::Internal) => {
                        Err(Miss::FieldWithheld {
                            row:   row.id().clone(),
                            field: field.clone(),
                        })
                    },
                    Some(_) => Ok(Target::Field(row, field.clone())),
                    None => {
                        Err(Miss::NoField {
                            row:   row.id().clone(),
                            field: field.clone(),
                        })
                    },
                }
            },
            more => {
                Err(Miss::NoField {
                    row:   row.id().clone(),
                    field: more.join("::"),
                })
            },
        }
    }

    /// `row`'s fields, each expression answered and typed against its field.
    ///
    /// # Errors
    ///
    /// Every refusal met; a row with any gives no fields.
    pub fn answer(
        &self,
        row: RowRef<'r>,
    ) -> Result<BTreeMap<String, Value<Resolved>>, Vec<Refusal>> {
        answer::answer(self, row)
    }

    /// What was refused of the spaces when the resolver was made.
    pub fn refusals(&self) -> &[Refusal] {
        &self.refused
    }

    /// The rows citing `id` that a reader in `from` may see: every one from the space the registry
    /// is of, and only its own from a space read by another.
    fn citing_of(&self, from: &Origin, id: &RowId) -> Vec<Citing<'r>> {
        self.citing
            .get(id)
            .into_iter()
            .flatten()
            .filter(|(by, _)| matches!(from, Origin::Own) || by.origin() == from)
            .filter_map(|(by, field)| {
                self.registry
                    .row_of(by.origin(), by.kind(), by.key())
                    .map(|row| {
                        Citing {
                            row,
                            field: field.clone(),
                        }
                    })
            })
            .collect()
    }
}

/// The row that `names`, a kind and the names after it written in `space`, names, and the names
/// left after its key: the one decision of which row a kind and a key name, over any store of rows.
/// `row_of` looks a row up by its folded kind and its key, `withheld` says whether a rule over the
/// whole set withheld an id, and `whole` is the id as written, which a miss names.
///
/// # Errors
///
/// `Miss::NothingNamed` where the first name is no kind, `Miss::Withheld` where a key the names
/// make was withheld, and `Miss::NoRow` where no key they make is a row.
pub(crate) fn locate<'n, R>(
    kinds: &crate::Kinds,
    space: &Origin,
    names: &'n [String],
    whole: &str,
    row_of: impl Fn(&str, &str) -> Option<R>,
    withheld: impl Fn(&RowId) -> bool,
) -> Result<(R, &'n [String]), Miss> {
    let first = names
        .first()
        .ok_or_else(|| Miss::NoRow(whole.to_string()))?;
    let kind = fold_name(first);
    if kinds.get(&kind).is_none() {
        return Err(Miss::NothingNamed(first.clone()));
    }
    for take in 2 ..= names.len() {
        let key = names[1 .. take].join("::");
        let id = RowId::new(space.clone(), kind.clone(), key.clone());
        if withheld(&id) {
            return Err(Miss::Withheld(id));
        }
        if let Some(row) = row_of(&kind, &key) {
            return Ok((row, &names[take ..]));
        }
    }
    Err(Miss::NoRow(whole.to_string()))
}

impl<'r> Resolve<'r> for Resolver<'r> {
    fn resolve(&self, from: &Origin, text: &str) -> Result<Target<'r>, Miss> {
        Resolver::resolve(self, from, text)
    }

    fn answer(&self, row: RowRef<'r>) -> Result<BTreeMap<String, Value<Resolved>>, Vec<Refusal>> {
        Resolver::answer(self, row)
    }

    fn refusals(&self) -> &[Refusal] {
        Resolver::refusals(self)
    }
}

#[cfg(test)]
mod tests;

impl Miss {
    /// Whether this is the absence of a field the renderer computes and no row declares, as
    /// [`Computed::of`] names them. It answers nothing here and is no fault of what asked.
    pub fn is_computed_field(&self) -> bool {
        matches!(
            self,
            Miss::NoField { row, field } if Computed::of(row.kind(), field).is_some()
        )
    }
}

impl std::fmt::Display for Miss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Miss::NotAnId(why) => write!(f, "{why:?}, so it is no id"),
            Miss::NothingNamed(name) => write!(f, "`{name}` names no space and no kind here"),
            Miss::CrossesSpaces {
                from,
                to,
            } => {
                write!(
                    f,
                    "written in {from:?}, it names {to:?}, which a space read by another never names"
                )
            },
            Miss::NoRow(id) => write!(f, "no row is `{id}`"),
            Miss::NotARow(argument) => {
                write!(f, "`{argument}` answers no row, and `refsto` takes a row")
            },
            Miss::Withheld(id) => {
                write!(
                    f,
                    "`{}` was withheld by a rule over the whole set",
                    id.path()
                )
            },
            Miss::NoField {
                row,
                field,
            } => write!(f, "`{}` has no field `{field}`", row.path()),
            Miss::FieldWithheld {
                row,
                field,
            } => {
                write!(
                    f,
                    "the field `{field}` of `{}` is declared internal, so it is withheld from every document",
                    row.path()
                )
            },
        }
    }
}
