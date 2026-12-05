//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The contract suite every resolver keeps, as one test, inside the crate or out of it.

use super::{Resolve, Resolver};
use crate::typed::{Closed, Registry};

mod laws_answers;
mod laws_ids;
mod world;

pub use laws_answers::{answers, citing};
pub use laws_ids::{
    downward,
    id_is_a_path,
    key_then_field,
    named_once,
    no_file,
    one_row,
    plain_rule,
    prefix,
};
pub use world::{FAR, FAR_ROWS, HOME, HOME_ROWS, WORLD, far, gathered, kinds, world};

/// What makes a resolver over a closed registry, for the suite.
pub trait ResolverFixture {
    type Made<'r>: Resolve<'r>;
    /// The resolver of `registry`, the space it is of named `own`, and `roots` the citation roots.
    fn make<'r>(
        &self,
        registry: &'r Registry<Closed>,
        own: Option<&str>,
        roots: &[&str],
    ) -> Self::Made<'r>;
}

/// The fixture of [`Resolver`].
#[derive(Clone, Copy, Debug, Default)]
pub struct OneResolver;

impl ResolverFixture for OneResolver {
    type Made<'r> = Resolver<'r>;

    fn make<'r>(
        &self,
        registry: &'r Registry<Closed>,
        own: Option<&str>,
        roots: &[&str],
    ) -> Resolver<'r> {
        Resolver::new(registry, own, roots)
    }
}

/// The laws a run applied.
#[derive(Debug, Default)]
pub struct Report {
    pub ran: Vec<&'static str>,
}

type Law<F> = fn(&F) -> Result<(), String>;

/// Every law, each with its name.
pub fn laws<F: ResolverFixture>() -> Vec<(&'static str, Law<F>)> {
    vec![
        ("1 an id is a path of the standard", id_is_a_path::<F>),
        ("2 an id answers one row", one_row::<F>),
        (
            "3 a plain id means the space it is written in",
            plain_rule::<F>,
        ),
        (
            "4 a reference into another space carries its name",
            prefix::<F>,
        ),
        (
            "5 nothing a space read by another writes reaches another",
            downward::<F>,
        ),
        (
            "6 a space is named once and never like a kind or a root",
            named_once::<F>,
        ),
        (
            "7 after a kind a key and at most one field",
            key_then_field::<F>,
        ),
        ("8 an id does not depend on the file", no_file::<F>),
        ("9 refsto lists exactly the rows citing a row", citing::<F>),
        ("10 an expression answers its field's type", answers::<F>),
    ]
}

/// Run every law over `f`; the first broken one is the error.
pub fn suite<F: ResolverFixture>(f: &F) -> Result<Report, String> {
    let mut report = Report::default();
    for (name, law) in laws::<F>() {
        law(f).map_err(|e| format!("law {name}: {e}"))?;
        report.ran.push(name);
    }
    Ok(report)
}
