//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one walk of the edges: every row citing a row, and the field it cites in.

use std::collections::{BTreeMap, BTreeSet};

use super::{Resolver, Target};
use crate::typed::{RowId, Scalar, Unresolved, Value};

/// For each row cited, the rows citing it and the field each cites in, each once. An edge is one
/// value of one row: a key in a field typed as a kind, read in the row's own space; an id in a
/// `ref` field that answers a row, read from the row's own space; a whole expression in either
/// that answers a row.
pub(super) fn edges(resolver: &Resolver<'_>) -> BTreeMap<RowId, Vec<(RowId, String)>> {
    let registry = resolver.registry();
    let mut found: BTreeMap<RowId, BTreeSet<(RowId, String)>> = BTreeMap::new();
    for row in registry.rows() {
        let origin = row.id().origin();
        let Some(kind) = row.kind() else { continue };
        for (name, value) in row.fields() {
            let Some(field) = kind.field(name) else { continue };
            for member in members(value) {
                let cited = match (member, &field.ty.scalar) {
                    (Value::Row(key), Scalar::Row(target)) => {
                        registry.row_of(origin, target, key).map(|r| r.id().clone())
                    },
                    (Value::Ref(text), _) => row_cited(resolver, origin, text),
                    (Value::Expr(e), Scalar::Ref | Scalar::Row(_)) => {
                        row_cited(resolver, origin, e.text())
                    },
                    _ => None,
                };
                if let Some(cited) = cited {
                    found
                        .entry(cited)
                        .or_default()
                        .insert((row.id().clone(), name.clone()));
                }
            }
        }
    }
    found
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect()
}

/// The members of a value: a list's, or the value alone.
fn members(value: &Value<Unresolved>) -> Vec<&Value<Unresolved>> {
    match value {
        Value::List(all) => all.iter().collect(),
        one => vec![one],
    }
}

/// The id of the row `text` answers, written in `origin`, where it answers one.
fn row_cited(resolver: &Resolver<'_>, origin: &crate::typed::Origin, text: &str) -> Option<RowId> {
    match resolver.resolve(origin, text) {
        Ok(Target::Row(row)) => Some(row.id().clone()),
        _ => None,
    }
}
