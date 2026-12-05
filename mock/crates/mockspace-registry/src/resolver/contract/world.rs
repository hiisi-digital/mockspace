//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The world every law reads, and how a law reads what a resolver answers.

use super::super::{Miss, Resolve, Target};
use crate::typed::{Closed, Kinds, Layer, Origin, Registry, Table};

/// The suite's world: one kind relating its rows through a field typed as the kind and a `ref`
/// list, with a field of every scalar type to answer into, a bounded integer and a closed set.
pub const WORLD: &str = r#"
[[registry.namespace]]
key = "note"

[[registry.namespace.field]]
name = "see"
type = "note[]"

[[registry.namespace.field]]
name = "rel"
type = "ref[]"

[[registry.namespace.field]]
name = "one"
type = "note"

[[registry.namespace.field]]
name = "cite"
type = "ref"

[[registry.namespace.field]]
name = "text"
type = "string"

[[registry.namespace.field]]
name = "label"
type = "string"

[[registry.namespace.field]]
name = "count"
type = "integer"
min = 0
max = 9

[[registry.namespace.field]]
name = "small"
type = "integer"
min = 0
max = 3

[[registry.namespace.field]]
name = "tier"
type = "string"
values = ["low", "high"]

[[registry.namespace.field]]
name = "on"
type = "boolean"

[[registry.namespace.field]]
name = "day"
type = "date"

[[registry.namespace.field]]
name = "at"
type = "time"

[[registry.namespace.field]]
name = "when"
type = "datetime"

[[registry.namespace.field]]
name = "long"
type = "span"
"#;

/// The name of the space the registry is of, and of the one read into it, in the host's naming.
pub const HOME: &str = "home";
pub const FAR: &str = "far-side";

/// The kinds every law reads against.
pub fn kinds() -> Kinds {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "suite",
        text:  WORLD,
    }]);
    assert!(
        refused.is_empty(),
        "the suite's world declares cleanly: {refused:?}"
    );
    kinds
}

/// A closed registry of `files`, each read under its origin through the table carrier.
pub fn gathered(files: &[(&Origin, &str, &str)]) -> Registry<Closed> {
    let mut reg = Registry::new(kinds());
    for (origin, path, text) in files {
        reg.gather(origin, &Table, path, text.as_bytes());
    }
    reg.close()
}

/// The space read into the registry, by the name it is read under.
pub fn far() -> Origin {
    Origin::Named(FAR.to_string())
}

/// The rows of the space the registry is of.
pub const HOME_ROWS: &str = r#"
[[note]]
id = "a"
see = ["b"]
rel = ["note::b", "far-side::note::x"]

[[note]]
id = "b"
text = "home b"

[[note]]
id = "c::d"
text = "deep"
"#;

/// The rows of the space read into it.
pub const FAR_ROWS: &str = r#"
[[note]]
id = "a"
text = "far a"

[[note]]
id = "x"
see = ["a"]
rel = ["note::a", "far-side::note::a"]
"#;

/// The world as the space the registry is of reads it: its own rows and the far side's.
pub fn world() -> Registry<Closed> {
    gathered(&[(&Origin::Own, "home.toml", HOME_ROWS), (&far(), "far/rows.toml", FAR_ROWS)])
}

/// The name an origin is written under in what a law reads: `own` for the space the registry is
/// of, a space's own name for one read into it.
pub(super) fn named(o: &Origin) -> String {
    match o {
        Origin::Own => "own".to_string(),
        Origin::Named(n) => n.clone(),
    }
}

/// What `text`, written in `from`, answers, each origin written by `at`: `origin|kind::key` for a
/// row, with `::field` for a field, `space|origin` for a space, the rows citing a row each so,
/// sorted; or the miss.
pub(super) fn said_by<'r, R: Resolve<'r>>(
    r: &R,
    from: &Origin,
    text: &str,
    at: &dyn Fn(&Origin) -> String,
) -> Result<String, Miss> {
    r.resolve(from, text).map(|t| {
        match t {
            Target::Space(o) => format!("space|{}", at(&o)),
            Target::Row(row) => format!("{}|{}", at(row.id().origin()), row.id().path()),
            Target::Field(row, f) => format!("{}|{}::{f}", at(row.id().origin()), row.id().path()),
            Target::Citing(all) => {
                let mut each: Vec<String> = all
                    .iter()
                    .map(|c| {
                        format!(
                            "{}|{}::{}",
                            at(c.row.id().origin()),
                            c.row.id().path(),
                            c.field
                        )
                    })
                    .collect();
                each.sort();
                each.join(", ")
            },
        }
    })
}

/// What `text`, written in `from`, answers, each origin by its name.
pub(super) fn said<'r, R: Resolve<'r>>(r: &R, from: &Origin, text: &str) -> Result<String, Miss> {
    said_by(r, from, text, &named)
}

pub(super) fn expect<'r, R: Resolve<'r>>(
    r: &R,
    from: &Origin,
    text: &str,
    want: &str,
) -> Result<(), String> {
    match said(r, from, text) {
        Ok(got) if got == want => Ok(()),
        got => {
            Err(format!(
                "`{text}` from {from:?} answered {got:?}, where `{want}` is owed"
            ))
        },
    }
}

pub(super) fn expect_miss<'r, R: Resolve<'r>>(
    r: &R,
    from: &Origin,
    text: &str,
    is: fn(&Miss) -> bool,
    what: &str,
) -> Result<(), String> {
    match said(r, from, text) {
        Err(m) if is(&m) => Ok(()),
        got => {
            Err(format!(
                "`{text}` from {from:?} answered {got:?}, where {what} is owed"
            ))
        },
    }
}
