//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry as text, which every renderer and lint view reads until values are resolved.

use std::collections::BTreeMap;

use super::carrier::Place;
use super::registry::{Closed, Registry};
use super::row::RowId;

/// Every row of a closed registry, its fields through the one projection, `Value::text`, in the
/// order of its ids. Nothing here is typed again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextView {
    pub rows: Vec<(RowId, Place, BTreeMap<String, String>)>,
}

impl TextView {
    pub fn of(registry: &Registry<Closed>) -> TextView {
        let rows = registry
            .rows()
            .map(|r| {
                (
                    r.id().clone(),
                    r.place().clone(),
                    r.fields()
                        .iter()
                        .map(|(k, v)| (k.clone(), v.text()))
                        .collect(),
                )
            })
            .collect();
        TextView {
            rows,
        }
    }
}
