//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The declarations of kinds, read from the layers of a config, and their fold.
//!
//! Whose rule is whose. The merge rule's (`renki_config::meet`): what two values of one shape do
//! when a higher layer meets a lower, asked here for the shape each key of a declaration has.
//! This crate's: which shape each key has, which the declaration types fix; that entries of
//! `registry.namespace` sharing a `key`, and of `field` sharing a `name`, are one entry; and that
//! two entries of one `key` in one layer are refused.

use std::collections::BTreeSet;

use notko::Outcome;
use renki_config::{Meet, Shape, meet};
use serde::Deserialize;

use super::refusal::Refusal;

/// One layer of a config: a label to name it by in a refusal, and its text.
#[derive(Clone, Copy, Debug)]
pub struct Layer<'a> {
    pub label: &'a str,
    pub text:  &'a str,
}

/// What of a layer the registry reads. Every other key of a config is another reader's.
#[derive(Deserialize, Default)]
#[serde(default)]
struct LayerText {
    registry: RegistryPart,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RegistryPart {
    namespace: Vec<KindDecl>,
}

/// `[[registry.namespace]]`: the one list of the keys a kind takes. Every key but `key` may be
/// left out, so a layer can say a key or leave it to the layer below.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
pub struct KindDecl {
    pub key:            String,
    pub title:          Option<String>,
    pub description:    Option<String>,
    pub value_field:    Option<String>,
    pub group_by:       Option<String>,
    pub console_direct: Option<bool>,
    /// The fields whose values are the leading names of a row's key, joined `::`.
    pub path:           Option<String>,
    #[serde(default)]
    pub field:          Vec<FieldDecl>,
}

/// `[[registry.namespace.field]]`: the one list of the keys a field takes.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
pub struct FieldDecl {
    pub name:        String,
    #[serde(rename = "type")]
    pub ty:          Option<String>,
    pub required:    Option<bool>,
    pub description: Option<String>,
    pub visibility:  Option<crate::FieldVisibility>,
    pub values:      Option<Vec<String>>,
    pub min:         Option<i64>,
    pub max:         Option<i64>,
}

/// The keys a declaration type takes, as serde's derive hands them to the deserializer: no list
/// of this crate's, and no error message's text.
pub fn fields_of<T: serde::de::DeserializeOwned>() -> &'static [&'static str] {
    struct Record(&'static [&'static str]);
    impl<'de> serde::Deserializer<'de> for &mut Record {
        type Error = serde::de::value::Error;

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
            option unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier
            ignored_any
        }

        fn deserialize_any<V: serde::de::Visitor<'de>>(
            self,
            _: V,
        ) -> Result<V::Value, Self::Error> {
            Err(serde::de::Error::custom("only a struct lists its keys"))
        }

        fn deserialize_struct<V: serde::de::Visitor<'de>>(
            self,
            _: &'static str,
            fields: &'static [&'static str],
            _: V,
        ) -> Result<V::Value, Self::Error> {
            self.0 = fields;
            Err(serde::de::Error::custom("recorded"))
        }
    }
    let mut r = Record(&[]);
    let _ = T::deserialize(&mut r);
    r.0
}

/// The merge rule's answers for the three shapes a declaration's keys have.
struct Rules {
    scalar: Meet,
    list:   Meet,
    tables: Meet,
}

impl Rules {
    fn ask() -> Result<Rules, String> {
        let one = |shape: Shape| {
            match meet(shape, shape, false) {
                Outcome::Ok(m) => Ok(m),
                Outcome::Err(e) => Err(format!("{e:?}")),
            }
        };
        Ok(Rules {
            scalar: one(Shape::Scalar)?,
            list:   one(Shape::List)?,
            tables: one(Shape::Tables)?,
        })
    }
}

/// One key of two entries, by the merge rule's answer for its shape. An answer the key cannot
/// take is handed back.
fn key<T>(
    rule: Meet,
    lower: &mut Option<T>,
    higher: Option<T>,
    append: impl FnOnce(&mut T, T),
) -> Result<(), Meet> {
    match (lower.as_mut(), higher) {
        (_, None) => Ok(()),
        (None, h) => {
            *lower = h;
            Ok(())
        },
        (Some(l), Some(h)) => {
            match rule {
                Meet::Over => {
                    *l = h;
                    Ok(())
                },
                Meet::Append => {
                    append(l, h);
                    Ok(())
                },
                other => Err(other),
            }
        },
    }
}

/// A key holding one value is never appended to.
fn no_append<T>(_: &mut T, _: T) {}

fn fold_field(r: &Rules, l: &mut FieldDecl, h: FieldDecl) -> Result<(), Meet> {
    key(r.scalar, &mut l.ty, h.ty, no_append)?;
    key(r.scalar, &mut l.required, h.required, no_append)?;
    key(r.scalar, &mut l.description, h.description, no_append)?;
    key(r.scalar, &mut l.visibility, h.visibility, no_append)?;
    key(r.list, &mut l.values, h.values, |l, h| l.extend(h))?;
    key(r.scalar, &mut l.min, h.min, no_append)?;
    key(r.scalar, &mut l.max, h.max, no_append)
}

/// Two entries of one kind, the lower first. `field` is appended by the merge rule's answer for
/// arrays of tables, and then, by this crate's rule, fields of one `name` are one field.
fn fold(r: &Rules, lower: &mut KindDecl, h: KindDecl) -> Result<(), Meet> {
    key(r.scalar, &mut lower.title, h.title, no_append)?;
    key(r.scalar, &mut lower.description, h.description, no_append)?;
    key(r.scalar, &mut lower.value_field, h.value_field, no_append)?;
    key(r.scalar, &mut lower.group_by, h.group_by, no_append)?;
    key(
        r.scalar,
        &mut lower.console_direct,
        h.console_direct,
        no_append,
    )?;
    key(r.scalar, &mut lower.path, h.path, no_append)?;
    if r.tables != Meet::Append {
        return Err(r.tables);
    }
    for f in h.field {
        match lower.field.iter_mut().find(|l| l.name == f.name) {
            None => lower.field.push(f),
            Some(l) => fold_field(r, l, f)?,
        }
    }
    Ok(())
}

/// Every key a layer writes in a declaration that the declaration types do not take.
fn unknown_keys(layer: &str, text: &str) -> Vec<Refusal> {
    let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else { return Vec::new() };
    let (kind_keys, field_keys) = (fields_of::<KindDecl>(), fields_of::<FieldDecl>());
    let entries = doc
        .get("registry")
        .and_then(|r| r.get("namespace"))
        .and_then(|n| n.as_array_of_tables());
    let mut out = Vec::new();
    for t in entries.into_iter().flat_map(|a| a.iter()) {
        let kind = t
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        for (k, _) in t.iter().filter(|(k, _)| !kind_keys.contains(k)) {
            out.push(Refusal::UnknownKey {
                layer: layer.into(),
                kind:  kind.clone(),
                field: None,
                key:   k.into(),
            });
        }
        for f in t
            .get("field")
            .and_then(|f| f.as_array_of_tables())
            .into_iter()
            .flat_map(|a| a.iter())
        {
            let name = f.get("name").and_then(|v| v.as_str()).map(String::from);
            for (k, _) in f.iter().filter(|(k, _)| !field_keys.contains(k)) {
                out.push(Refusal::UnknownKey {
                    layer: layer.into(),
                    kind:  kind.clone(),
                    field: name.clone(),
                    key:   k.into(),
                });
            }
        }
    }
    out
}

/// A kind's name as every name a reference reads is folded, by `mockspace-refnames`: a hyphen is
/// an underscore and a capital its lower case. A name that fold makes no name of is handed back as
/// written, and a declaration of it is refused.
pub(crate) fn fold_name(name: &str) -> String {
    mockspace_refnames::fold(name).map_or_else(|| name.to_string(), |f| f.to_string())
}

/// The declarations of `layers`, lowest first, folded into one entry per kind in the order each
/// kind first appears, with every refusal of the read and the fold.
pub(crate) fn fold_layers(layers: &[Layer<'_>]) -> (Vec<KindDecl>, Vec<Refusal>) {
    match Rules::ask() {
        Ok(rules) => fold_with(&rules, layers),
        Err(why) => {
            let why = format!("the merge rule refuses a shape a declaration has: {why}");
            (Vec::new(), vec![Refusal::DeclarationUnread {
                layer: "(every layer)".into(),
                why,
            }])
        },
    }
}

/// `fold_layers` under the answers of the merge rule it is handed.
fn fold_with(rules: &Rules, layers: &[Layer<'_>]) -> (Vec<KindDecl>, Vec<Refusal>) {
    let mut refusals = Vec::new();
    let mut folded: Vec<KindDecl> = Vec::new();
    for layer in layers {
        refusals.extend(unknown_keys(layer.label, layer.text));
        let read: LayerText = match toml_edit::de::from_str(layer.text) {
            Ok(r) => r,
            Err(e) => {
                refusals.push(Refusal::DeclarationUnread {
                    layer: layer.label.into(),
                    why:   e.to_string(),
                });
                continue;
            },
        };
        let mut seen = BTreeSet::new();
        for mut d in read.registry.namespace {
            d.key = fold_name(&d.key);
            if !seen.insert(d.key.clone()) {
                refusals.push(Refusal::DuplicateKindKey {
                    layer: layer.label.into(),
                    key:   d.key,
                });
                continue;
            }
            let key = d.key.clone();
            // A kind first declared in this layer folds onto a fresh entry of its key, so its own
            // fields of one name meet as those of two layers do, and the entry joins the table
            // only once the fold has taken it: a refused first declaration leaves no empty kind.
            let slot = folded.iter().position(|k| k.key == key);
            let mut fresh = KindDecl {
                key: key.clone(),
                ..KindDecl::default()
            };
            let lower = slot.map_or(&mut fresh, |i| &mut folded[i]);
            match fold(rules, lower, d) {
                Ok(()) if slot.is_none() => folded.push(fresh),
                Ok(()) => {},
                Err(answer) => {
                    let why = format!(
                        "the merge rule answers {answer:?} for a key of `{key}` that cannot take it"
                    );
                    refusals.push(Refusal::DeclarationUnread {
                        layer: layer.label.into(),
                        why,
                    });
                },
            }
        }
    }
    (folded, refusals)
}

#[cfg(test)]
#[path = "decl_tests.rs"]
mod tests;
