//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tree whose kinds are declared, read through the registry.
//!
//! The files are gathered through the registry's `Table` carrier against the kinds the config
//! declares and closed, so a row is its folded kind, its key and its typed fields; where a
//! reference lands is the registry's resolver. What the registry has no counterpart of, the
//! digest of a long value, the type word of a value, the stamp forms and the walk that says
//! whether a cited path is there, is the facts of the other shape's, unchanged.

use std::fs;
use std::path::Path;

use mockspace_registry::resolver::{Miss, Target};
use mockspace_registry::typed::{
    Closed,
    Kinds,
    Layer,
    Origin,
    Refusal as Refused,
    Registry,
    Scalar,
    Table,
    Unresolved,
    Value as Typed,
};
use mockspace_registry::{Resolver, RowId};

use crate::config::{ConfigRefusal, Settings, Source, directory, text, wrong};
use crate::emit::{Asked, Item, Lookup, Written, emit};
use crate::fact::Fact;
use crate::resolve::{Landed, Targets, Tree};
use crate::row::{Refusal, Row, RowReader, Value};
use crate::run::Run;
use crate::shape::Shape;
use crate::walk::files_of;

/// A tree whose kinds are declared: the space it is of, the directory of its table files, the
/// text that declares its kinds, and what both shapes are read with.
///
/// It is made by reading a config text, which `Described::from_text` does, and holds its fields
/// private, so no value of it carries a declaration that reading has not checked:
///
/// ```compile_fail,E0451
/// let _ = mockspace_facts::Declared {
///     space:    "here".to_string(),
///     dir:      "registry".to_string(),
///     layer:    String::new(),
///     settings: mockspace_facts::Settings::default(),
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared {
    space:    String,
    dir:      String,
    layer:    String,
    settings: Settings,
}

impl Declared {
    /// The name of the space the tree is of, by which a reference may name it.
    #[must_use]
    pub fn space(&self) -> &str {
        &self.space
    }

    /// The directory of the table files, from the root of the run.
    #[must_use]
    pub fn dir(&self) -> &str {
        &self.dir
    }

    /// The text of the config, handed to the registry whole as the layer that declares the kinds.
    #[must_use]
    pub fn layer(&self) -> &str {
        &self.layer
    }

    /// What both shapes are read with.
    #[must_use]
    pub const fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The declared shape of the config `layer`, whose top-level pairs are `top`.
    ///
    /// # Errors
    ///
    /// A [`ConfigRefusal`] naming the key where one is not a key of this shape, a value is not what
    /// its key holds, or the space is left out.
    pub(crate) fn from_parts(layer: &str, top: &[(String, Value)]) -> Result<Self, ConfigRefusal> {
        let mut space = None;
        let mut dir = "registry".to_string();
        let mut settings = Settings::default();
        for (key, value) in top {
            match key.as_str() {
                "space" => space = Some(text("space", value)?),
                "registry" => dir = registry_table(value)?.unwrap_or(dir),
                other => {
                    if !settings.take(other, value)? {
                        return Err(ConfigRefusal(format!("unknown key `{other}`")));
                    }
                },
            }
        }
        let space = space.ok_or_else(|| {
            ConfigRefusal("a config with a `registry` table names its `space`".to_string())
        })?;
        Ok(Self {
            space,
            dir,
            layer: layer.to_string(),
            settings,
        })
    }
}

/// The directory a `registry` table names, if it names one; its `namespace` is the registry's to
/// read, and every other key is refused.
fn registry_table(value: &Value) -> Result<Option<String>, ConfigRefusal> {
    let Value::Table(pairs) = value else {
        return Err(wrong("registry", "a table"));
    };
    let mut dir = None;
    for (key, value) in pairs {
        match key.as_str() {
            "dir" => dir = Some(directory("registry.dir", value)?),
            "namespace" => {
                if !matches!(value, Value::Array(_)) {
                    return Err(wrong("registry.namespace", "an array of tables"));
                }
            },
            other => return Err(ConfigRefusal(format!("unknown key `registry.{other}`"))),
        }
    }
    Ok(dir)
}

impl Shape for Declared {
    fn facts(&self, root: &Path, _readers: &[&dyn RowReader]) -> Run {
        let mut refusals: Vec<Refusal> = Vec::new();
        let (kinds, declared) = Kinds::from_layers(&[Layer {
            label: "the config",
            text:  &self.layer,
        }]);
        refusals.extend(declared.iter().map(refusal));
        let source = Source::new(
            self.dir.clone(),
            Vec::new(),
            "toml".to_string(),
            String::new(),
        );
        let mut gathering = Registry::new(kinds);
        for file in files_of(root, &source, &mut refusals) {
            match fs::read(root.join(&file)) {
                Ok(bytes) => gathering.gather(&Origin::Own, &Table, &file, &bytes),
                Err(e) => {
                    refusals.push(Refusal {
                        file,
                        reason: format!("cannot read: {e}"),
                    });
                },
            }
        }
        let closed = gathering.close();
        refusals.extend(closed.refusals().iter().map(refusal));
        let roots: Vec<&str> = self.settings.roots().iter().map(|r| r.name()).collect();
        let resolver = Resolver::new(&closed, Some(&self.space), &roots);
        refusals.extend(resolver.refusals().iter().map(refusal));

        let items = items_of(&closed);
        let landing = Landing {
            resolver: &resolver,
        };
        let tree = Tree::new(root);
        let lookup = Lookup {
            settings: &self.settings,
            scan:     None,
            targets:  &landing,
            tree:     &tree,
        };
        let facts: Vec<Fact> = emit(&items, &lookup);
        Run::sorted(facts, refusals)
    }
}

/// A refusal of the registry as a refusal of the run, naming the file of its place where it has
/// one.
fn refusal(r: &Refused) -> Refusal {
    Refusal {
        file:   r
            .place()
            .map_or_else(|| "the config".to_string(), |p| p.file().to_string()),
        reason: format!("{}: {}", r.kind(), r.detail()),
    }
}

/// Every row of a closed registry as the item the facts of a row are made of: the `id` first and
/// counted, the typed fields as the values of the other shape, and the references its kind
/// declares.
fn items_of(closed: &Registry<Closed>) -> Vec<Item> {
    let mut items = Vec::new();
    for row in closed.rows() {
        let id = row.id();
        let mut fields = vec![("id".to_string(), Value::Text(id.key().to_string()))];
        let mut refs = Vec::new();
        for (name, value) in row.fields() {
            fields.push((name.clone(), plain(value)));
            if let Some(field) = row.kind().and_then(|k| k.field(name)) {
                written(&field.ty.scalar, name, value, &mut refs);
            }
        }
        items.push(Item {
            file: row.place().file().to_string(),
            reader: None,
            key: id.key().to_string(),
            id_of: Some("id".to_string()),
            row: Row {
                space: id.kind().to_string(),
                fields,
            },
            refs,
        });
    }
    items
}

/// The references a value of a field typed `scalar` writes, one for each member of a list. The
/// registry takes the same four as edges: a key in a field typed as a kind, a path in a `ref`
/// field, and a whole expression in either.
fn written(scalar: &Scalar, field: &str, value: &Typed<Unresolved>, out: &mut Vec<Written>) {
    let one = |value: String, text: String, asked: Asked| {
        Written {
            field: field.to_string(),
            value,
            text,
            asked,
        }
    };
    match (value, scalar) {
        (Typed::Row(key), Scalar::Row(kind)) => {
            out.push(one(key.clone(), format!("{kind}::{key}"), Asked::Key));
        },
        (Typed::Ref(path), Scalar::Ref) => out.push(one(path.clone(), path.clone(), Asked::Path)),
        (Typed::Expr(e), Scalar::Ref | Scalar::Row(_)) => {
            out.push(one(value.text(), e.text().to_string(), Asked::Path));
        },
        (Typed::List(items), _) => items.iter().for_each(|i| written(scalar, field, i, out)),
        _ => {},
    }
}

/// A typed value as the value of the other shape: a moment, a string, a number, a boolean or an
/// array, each the text and the type a TOML value of that shape prints.
fn plain(value: &Typed<Unresolved>) -> Value {
    match value {
        Typed::String(s) | Typed::Ref(s) | Typed::Row(s) => Value::Text(s.clone()),
        Typed::Integer(n) => Value::Int(*n),
        Typed::Boolean(b) => Value::Bool(*b),
        Typed::Date(_) | Typed::Time(_) | Typed::Datetime(_) => Value::Moment(value.text()),
        Typed::List(items) => Value::Array(items.iter().map(plain).collect()),
        Typed::Span(_) | Typed::Expr(_) => Value::Text(value.text()),
    }
}

/// Where the registry's resolver lands a reference written in the tree's own space.
struct Landing<'r> {
    resolver: &'r Resolver<'r>,
}

impl Landing<'_> {
    /// A row as `<kind>::<key>`, behind the name of its space where it is another's.
    fn of(id: &RowId) -> String {
        match id.origin() {
            Origin::Own => format!("{}::{}", id.kind(), id.key()),
            Origin::Named(name) => format!("{name}::{}::{}", id.kind(), id.key()),
        }
    }

    fn dead(to: String) -> Option<Landed> {
        Some(Landed {
            to,
            state: "dead",
        })
    }
}

impl Targets for Landing<'_> {
    fn landed(&self, segs: &[&str]) -> Option<Landed> {
        let text = segs.join("::");
        let resolved = |to: String| {
            Some(Landed {
                to,
                state: "resolved",
            })
        };
        match self.resolver.resolve(&Origin::Own, &text) {
            Ok(Target::Row(row)) => resolved(Self::of(row.id())),
            Ok(Target::Field(row, field)) => resolved(format!("{}::{field}", Self::of(row.id()))),
            Ok(Target::Space(origin)) => {
                self.resolver
                    .spaces()
                    .name_of(&origin)
                    .and_then(|n| resolved(n.as_str().to_string()))
            },
            Ok(Target::Citing(_)) => None,
            Err(Miss::NoRow(id)) => Self::dead(id),
            Err(Miss::Withheld(id)) => Self::dead(Self::of(&id)),
            Err(Miss::NoField {
                row,
                field,
            }) => Self::dead(format!("{}::{field}", Self::of(&row))),
            Err(
                Miss::NotAnId(_)
                | Miss::NothingNamed(_)
                | Miss::CrossesSpaces {
                    ..
                }
                | Miss::NotARow(_),
            ) => None,
        }
    }
}
