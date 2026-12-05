//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The kinds table: every kind the layers declare, folded and checked once.

use std::collections::{BTreeMap, BTreeSet};

use super::decl::{KindDecl, Layer, fold_layers};
use super::raw::Raw;
use super::refusal::Refusal;
use super::value::{SCALARS, Scalar, Type};

/// The kinds this crate ships, `vocab` and `reference`, as the lowest layer: the same text a
/// config holds.
const SHIPPED: &str = include_str!("shipped.toml");

/// The label the shipped layer is named by in a refusal.
const SHIPPED_LABEL: &str = "(the shipped kinds)";

/// A field of a kind, after the layers are folded and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name:        String,
    pub ty:          Type,
    pub required:    bool,
    pub description: Option<String>,
    pub visibility:  crate::FieldVisibility,
    /// The closed set, empty where the field takes any value of its type.
    pub values:      Vec<String>,
    pub min:         Option<i64>,
    pub max:         Option<i64>,
}

/// A kind, after the layers are folded and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub name:           String,
    pub title:          Option<String>,
    pub description:    Option<String>,
    pub value_field:    Option<String>,
    pub group_by:       Option<String>,
    pub console_direct: bool,
    /// The fields the leading names of a key fold into, in order.
    pub path:           Vec<String>,
    /// In the order each field first appears, the lower layer first.
    pub fields:         Vec<Field>,
}

impl Kind {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// What a rendered document heads the kind with: its `title`, else its name.
    pub fn title(&self) -> String {
        self.title.clone().unwrap_or_else(|| self.name.clone())
    }
}

/// The kinds table. Its only constructor reads declaration layers.
#[derive(Clone, Debug)]
pub struct Kinds {
    kinds:   Vec<Kind>,
    shipped: BTreeSet<String>,
}

impl Kinds {
    /// The kinds of `layers`, lowest first, with the shipped kinds below them all, and every
    /// refusal of the read, the fold and the checks. A kind a check refuses is not in the table.
    pub fn from_layers(layers: &[Layer<'_>]) -> (Kinds, Vec<Refusal>) {
        let mut all = vec![Layer {
            label: SHIPPED_LABEL,
            text:  SHIPPED,
        }];
        all.extend_from_slice(layers);
        let (folded, mut refusals) = fold_layers(&all);
        let (shipped, _) = fold_layers(&all[.. 1]);
        let names: BTreeSet<String> = folded.iter().map(|k| k.key.clone()).collect();
        let value_kinds: BTreeMap<&str, &str> = folded
            .iter()
            .filter_map(|k| Some((k.key.as_str(), k.value_field.as_deref()?)))
            .collect();
        let mut kinds = Vec::new();
        for d in &folded {
            match check(d, &names, &value_kinds) {
                Ok(k) => kinds.push(k),
                Err(mut r) => refusals.append(&mut r),
            }
        }
        (
            Kinds {
                kinds,
                shipped: shipped.into_iter().map(|k| k.key).collect(),
            },
            refusals,
        )
    }

    /// The kind of `name`, written as a kind is declared or as names are folded.
    pub fn get(&self, name: &str) -> Option<&Kind> {
        let name = super::decl::fold_name(name);
        self.kinds.iter().find(|k| k.name == name)
    }

    /// Every kind, in the order it was first declared.
    pub fn iter(&self) -> impl Iterator<Item = &Kind> {
        self.kinds.iter()
    }

    /// The kinds the shipped layer declares: the roots a reference names bare.
    pub fn bare_roots(&self) -> impl Iterator<Item = &str> {
        self.kinds
            .iter()
            .filter(|k| self.shipped.contains(&k.name))
            .map(|k| k.name.as_str())
    }

    /// The declared kind nearest `name`, where one is within two edits.
    pub fn nearest(&self, name: &str) -> Option<&str> {
        self.kinds
            .iter()
            .map(|k| (distance(&k.name, name), k.name.as_str()))
            .filter(|(d, _)| *d <= 2)
            .min()
            .map(|(_, n)| n)
    }

    /// The kinds whose name is also a citation root of `roots`.
    pub fn root_collisions<'a>(&self, roots: impl IntoIterator<Item = &'a str>) -> Vec<Refusal> {
        let roots: BTreeSet<&str> = roots.into_iter().collect();
        self.kinds
            .iter()
            .filter(|k| roots.contains(k.name.as_str()))
            .map(|k| {
                Refusal::RootCollision {
                    kind: k.name.clone(),
                }
            })
            .collect()
    }
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0 ..= b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for j in 0 .. b.len() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != b[j]))
                .min(row[j] + 1)
                .min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// The raw form a listed value is typed from: an integer or a boolean as written plainly, any
/// other value as text, so a listed value is typed by the same function a row's value is.
fn listed(ty: &Type, v: &str) -> Option<Raw> {
    match ty.scalar {
        Scalar::Integer => {
            v.parse::<i64>()
                .ok()
                .filter(|n| n.to_string() == v)
                .map(Raw::Int)
        },
        Scalar::Boolean => v.parse::<bool>().ok().map(Raw::Bool),
        _ => Some(Raw::Str(v.to_string())),
    }
}

/// Every check a declaration takes, once, on the folded declaration.
fn check(
    d: &KindDecl,
    names: &BTreeSet<String>,
    value_kinds: &BTreeMap<&str, &str>,
) -> Result<Kind, Vec<Refusal>> {
    let kind = || d.key.clone();
    let mut out = Vec::new();
    if mockspace_refnames::fold(&d.key).is_none() {
        out.push(Refusal::MalformedKindKey {
            key: kind(),
        });
    }
    if crate::RESERVED_ROOTS.contains(&d.key.as_str()) {
        out.push(Refusal::ReservedName {
            kind: kind(),
        });
    }
    if SCALARS.contains(&d.key.as_str()) {
        out.push(Refusal::ShadowsType {
            kind: kind(),
        });
    }
    let mut fields = Vec::new();
    for f in &d.field {
        let field = || f.name.clone();
        if f.name == "id" {
            out.push(Refusal::ReservedField {
                kind:  kind(),
                field: field(),
            });
            continue;
        }
        let Some(spelled) = &f.ty else {
            out.push(Refusal::FieldWithoutType {
                kind:  kind(),
                field: field(),
            });
            continue;
        };
        let Some(ty) = Type::parse(spelled, |k| names.contains(k)) else {
            out.push(Refusal::UnknownType {
                kind:  kind(),
                field: field(),
                ty:    spelled.clone(),
            });
            continue;
        };
        if let Scalar::Row(target) = &ty.scalar
            && value_kinds.contains_key(target.as_str())
        {
            out.push(Refusal::ValueNamespaceTarget {
                kind:   kind(),
                field:  field(),
                target: target.clone(),
            });
        }
        if (f.min.is_some() || f.max.is_some()) && ty.scalar != Scalar::Integer {
            let why = format!(
                "a bound on a field of type `{ty}`, which only an integer or a list of integers takes"
            );
            out.push(Refusal::MisplacedBound {
                kind: kind(),
                field: field(),
                why,
            });
        }
        if let (Some(lo), Some(hi)) = (f.min, f.max)
            && lo > hi
        {
            out.push(Refusal::MisplacedBound {
                kind:  kind(),
                field: field(),
                why:   format!("`min` {lo} above `max` {hi}"),
            });
        }
        let made = Field {
            name:        f.name.clone(),
            ty:          ty.clone(),
            required:    f.required.unwrap_or(false),
            description: f.description.clone(),
            visibility:  f.visibility.unwrap_or_default(),
            values:      Vec::new(),
            min:         f.min,
            max:         f.max,
        };
        let scalar = Type {
            scalar: ty.scalar.clone(),
            list:   false,
        };
        for v in f.values.iter().flatten() {
            let fits = listed(&ty, v).is_some_and(|raw| made.typed_as(&scalar, &raw).is_ok());
            if !fits {
                out.push(Refusal::UnfitValue {
                    kind:  kind(),
                    field: field(),
                    ty:    ty.to_string(),
                    value: v.clone(),
                });
            }
        }
        fields.push(Field {
            values: f.values.clone().unwrap_or_default(),
            ..made
        });
    }
    for (key, named) in [("value_field", &d.value_field), ("group_by", &d.group_by)] {
        if let Some(named) = named
            && !fields.iter().any(|f: &Field| &f.name == named)
        {
            out.push(Refusal::UnfitNamedField {
                kind:  kind(),
                key:   key.to_string(),
                field: named.clone(),
            });
        }
    }
    let path: Vec<String> = d
        .path
        .as_deref()
        .map(|p| p.split("::").map(String::from).collect())
        .unwrap_or_default();
    for p in &path {
        let holds_one_row = fields.iter().any(|f| {
            &f.name == p
                && matches!(f.ty, Type {
                    scalar: Scalar::Row(_),
                    list:   false,
                })
        });
        if !holds_one_row {
            out.push(Refusal::UnfitPathField {
                kind:  kind(),
                field: p.clone(),
            });
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    Ok(Kind {
        name: d.key.clone(),
        title: d.title.clone(),
        description: d.description.clone(),
        value_field: d.value_field.clone(),
        group_by: d.group_by.clone(),
        console_direct: d.console_direct.unwrap_or(false),
        path,
        fields,
    })
}

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod tests;
