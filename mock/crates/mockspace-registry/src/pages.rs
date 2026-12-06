//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What every page is rendered against, and how the renderer presents what the resolver answers.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::resolve::Ctx;
use crate::resolver::{Computed, Miss, Resolver, Target};
use crate::typed::{Origin, RowRef, Scalar};
use crate::{Found, RegistryEnv, TextRow, TextView, format_citation, row_fields, short_citation};

/// The resolver of a closed registry and its rows as text, each field with the references inside
/// it written, which `resolve_data` gives. Every page is rendered against one, so the renderer
/// reads the answers the gates read. It reads as its rows as text wherever only they are wanted.
pub struct Pages<'r> {
    resolver: Resolver<'r>,
    view:     TextView,
}

impl<'r> Pages<'r> {
    pub(crate) const fn new(resolver: Resolver<'r>, view: TextView) -> Self {
        Pages {
            resolver,
            view,
        }
    }

    /// The pages of a registry with no kinds and no rows, for a page rendered where none is read:
    /// every reference to a row answers nothing on it.
    #[must_use]
    pub fn empty() -> Pages<'static> {
        static EMPTY: std::sync::OnceLock<crate::Registry<crate::Closed>> =
            std::sync::OnceLock::new();
        let registry =
            EMPTY.get_or_init(|| crate::Registry::new(crate::Kinds::from_layers(&[]).0).close());
        Pages::new(Resolver::new(registry, None, &[]), TextView::default())
    }

    pub const fn resolver(&self) -> &Resolver<'r> {
        &self.resolver
    }

    pub const fn view(&self) -> &TextView {
        &self.view
    }

    /// What `expr` finds, before anything decides how to show it: what a page renders, in the
    /// form `cargo mock query` shows for a terminal.
    pub fn found(
        &self,
        expr: &str,
        roots: &BTreeMap<String, String>,
        repo_root: &Path,
        docs_dir: &Path,
        cfg: &dyn RegistryEnv,
    ) -> Option<Found> {
        let ctx = Ctx::new(&self.resolver, &self.view, roots, repo_root, docs_dir, cfg);
        crate::resolve::found(expr, &ctx)
    }
}

impl core::ops::Deref for Pages<'_> {
    type Target = TextView;

    fn deref(&self) -> &TextView {
        &self.view
    }
}

/// What the resolver answers for `path`, a reference to a row, as a page shows it; nothing where
/// it answers a miss the page has nothing for, so the placeholder stays as written and the gates
/// report it.
pub(crate) fn answer(path: &str, ctx: &Ctx<'_>) -> Option<Found> {
    match ctx.resolver.resolve(&Origin::Own, path) {
        Ok(Target::Row(row)) => Some(row_found(row, ctx)),
        Ok(Target::Field(row, field)) => field_found(row, &field, ctx),
        Ok(Target::Space(_) | Target::Citing(_)) => None,
        Err(Miss::FieldWithheld {
            ..
        }) => Some(Found::Hidden),
        Err(miss) if miss.is_computed_field() => computed(&miss, ctx),
        Err(_) => None,
    }
}

/// The row `row` as text: the view's, where the references of its fields are written, else the
/// row's own fields as written.
pub(crate) fn text_of<'a>(row: RowRef<'_>, view: &'a TextView) -> Cow<'a, TextRow> {
    let id = row.id();
    if let Some(found) = view.get(&format!("{}::{}", id.kind(), id.key())) {
        return Cow::Borrowed(found);
    }
    Cow::Owned(TextRow {
        kind:   id.kind().to_string(),
        key:    id.key().to_string(),
        source: PathBuf::from(row.place().file()),
        line:   row.place().line(),
        fields: row
            .fields()
            .iter()
            .map(|(k, v)| (k.clone(), v.text()))
            .collect(),
    })
}

/// A row as a page shows it: a row of the kind whose rows have a citation as its short citation, a
/// row of a kind that declares a value field as that value, any other as itself.
fn row_found(row: RowRef<'_>, ctx: &Ctx<'_>) -> Found {
    let text = text_of(row, ctx.view);
    if Computed::Citation.kind() == Some(row.id().kind()) {
        return Found::Citation {
            text: short_citation(&text),
            link: None,
        };
    }
    let kind = row.kind();
    if let Some(v) = kind
        .and_then(|k| k.value_field.as_ref())
        .and_then(|f| text.fields.get(f))
    {
        return Found::Field(v.clone());
    }
    Found::Row {
        namespace: text.kind.clone(),
        slug:      text.key.clone(),
        fields:    kind.map(|k| row_fields(k, &text)).unwrap_or_default(),
    }
}

/// A field of a row as a page shows it. A field typed as a kind shows each key it holds as that
/// row is shown, a key naming no row as written; a declared field the row leaves out shows nothing.
fn field_found(row: RowRef<'_>, field: &str, ctx: &Ctx<'_>) -> Option<Found> {
    let text = text_of(row, ctx.view);
    let value = text.fields.get(field).cloned().unwrap_or_default();
    let target = row.kind()?.field(field).and_then(|f| {
        match &f.ty.scalar {
            Scalar::Row(t) => Some(t.clone()),
            _ => None,
        }
    });
    let Some(target) = target.filter(|_| !value.trim().is_empty()) else {
        return Some(Found::Field(value));
    };
    Some(Found::List(
        crate::refpath::list(&value)
            .map(|slug| {
                let expr = format!("{target}::{slug}");
                crate::resolve::resolve_expr(&expr, ctx)
                    .unwrap_or_else(|| format!("{{{{ {expr} }}}}"))
            })
            .collect(),
    ))
}

/// The computed field a miss names, as a page shows it.
fn computed(miss: &Miss, ctx: &Ctx<'_>) -> Option<Found> {
    let Miss::NoField {
        row,
        field,
    } = miss
    else {
        return None;
    };
    let found = ctx
        .resolver
        .registry()
        .row_of(row.origin(), row.kind(), row.key())?;
    Some(match Computed::of(row.kind(), field)? {
        Computed::Id => Found::Field(row.key().to_string()),
        Computed::Citation => {
            Found::Citation {
                text: format_citation(&text_of(found, ctx.view)),
                link: None,
            }
        },
    })
}
