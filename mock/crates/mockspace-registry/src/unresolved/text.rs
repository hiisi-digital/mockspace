//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the expression of a placeholder is: a reference to a row, a text the standard refuses, or
//! something no reader of rows takes.

use std::borrow::Cow;
use std::collections::BTreeSet;

use crate::refpath::NotAReference;
use crate::typed::fold_name;
use crate::{CRATE_ROOT, REGISTRY_ROOT};

/// `expr` with a postfix chain taken off and `pathof`, `sourcesof` or `refsto` unwrapped.
fn unwrapped(expr: &str) -> Cow<'_, str> {
    let mut expr = Cow::Borrowed(expr.trim());
    if let Some((without_chain, _)) = crate::resolve::split_methods(&expr) {
        expr = Cow::Owned(without_chain);
    }
    for operation in ["pathof", "sourcesof", "refsto"] {
        if let Some(inner) = crate::operation(&expr, operation) {
            return Cow::Owned(inner.to_string());
        }
    }
    expr
}

/// The id a placeholder's expression names, when it is a reference to a row: after a postfix chain
/// is taken off and `pathof`, `sourcesof` or `refsto` is unwrapped, a path of two names or more
/// whose first name, after an optional `reg`, is no root and not `crates`.
pub(crate) fn row_path(expr: &str, roots: &BTreeSet<String>) -> Option<String> {
    let expr = unwrapped(expr);
    let names = crate::names(&expr).ok()?;
    let names = match names.split_first() {
        Some((first, rest)) if *first == REGISTRY_ROOT => rest,
        _ => &names[..],
    };
    let first = names.first()?;
    if names.len() < 2 || *first == CRATE_ROOT || roots.contains(&fold_name(first)) {
        return None;
    }
    Some(names.join("::"))
}

/// Why the standard refuses `expr`, the inside of a placeholder, when it does: so unwrapped, it is
/// neither an id nor a citation under the standard, the spelling before the standard among such
/// texts.
pub(crate) fn refused(expr: &str) -> Option<NotAReference> {
    let expr = unwrapped(expr);
    let why = crate::names(&expr).err()?;
    crate::FileRef::read(&expr).is_err().then_some(why)
}
