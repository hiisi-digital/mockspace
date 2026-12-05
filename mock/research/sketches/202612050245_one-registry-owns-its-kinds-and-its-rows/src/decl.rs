//! Declarations of kinds, read from the layers of a config, folded, and checked once into the
//! kinds table.
//!
//! Whose rule is whose. The stack's (`renki_config::meet`): what two values of one shape do
//! when a higher layer meets a lower, asked here for the shape each key of a declaration has.
//! This crate's: which shape each key has (the declaration types fix it), that entries of
//! `registry.namespace` sharing a `key`, and of `field` sharing a `name`, are one entry, and
//! that two entries of one `key` in one layer are refused.

use std::collections::{BTreeMap, BTreeSet};

use notko::Outcome;
use renki_config::{Meet, Shape, meet};
use serde::Deserialize;

use crate::Refusal;
use crate::value::{SCALARS, Scalar, Type};

/// The kinds this crate ships, as the lowest layer: the same declaration text a config holds.
pub const BUILTINS: &str = include_str!("builtins.toml");

/// One layer of a config: a label to name it by, and its text.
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

/// `[[registry.namespace]]`. The struct is the one list of the keys a kind takes; a key it
/// does not name is reported by name, as `unknown-config-key`, and read as nothing. Every key
/// but `key` is optional, so a layer can say a key or leave it to the layer below.
#[derive(Deserialize, Clone, Debug, Default)]
#[cfg_attr(feature = "deny_unknown", serde(deny_unknown_fields))]
pub struct KindDecl {
    #[cfg(feature = "extra_key")]
    pub stray:          Option<String>,
    pub key:            String,
    pub title:          Option<String>,
    pub description:    Option<String>,
    pub value_field:    Option<String>,
    pub group_by:       Option<String>,
    pub console_direct: Option<bool>,
    /// Fields whose values are the leading names of a row's key, joined `::`.
    pub path:           Option<String>,
    #[serde(default)]
    pub field:          Vec<FieldDecl>,
}

/// `[[registry.namespace.field]]`, the one list of the keys a field takes.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct FieldDecl {
    pub name:        String,
    #[serde(rename = "type")]
    pub ty:          Option<String>,
    pub required:    Option<bool>,
    pub description: Option<String>,
    pub visibility:  Option<String>,
    pub values:      Option<Vec<String>>,
    pub min:         Option<i64>,
    pub max:         Option<i64>,
}

/// The keys a declaration type takes, as serde's derive lists them: no list of this crate's.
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

/// The stack's answer for two values of `shape`.
fn stack(shape: Shape) -> Result<Meet, String> {
    match meet(shape, shape, false) {
        Outcome::Ok(m) => Ok(m),
        Outcome::Err(e) => Err(format!("{e:?}")),
    }
}

/// One key of two entries, by the stack's answer for its shape.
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

/// The stack's answers for the three shapes a declaration's keys have.
struct Rules {
    scalar: Meet,
    list:   Meet,
    tables: Meet,
}

/// A scalar can only be replaced: the stack answering otherwise is refused by name.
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

/// Two entries of one kind, the lower first. `field` is appended by the stack's answer for
/// arrays of tables, and then, by this crate's rule, entries of one `name` are one entry.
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
    let mut out = Vec::new();
    let entries = doc
        .get("registry")
        .and_then(|r| r.get("namespace"))
        .and_then(|n| n.as_array_of_tables());
    for t in entries.into_iter().flat_map(|a| a.iter()) {
        let kind = t
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        for (k, _) in t.iter().filter(|(k, _)| !kind_keys.contains(k)) {
            out.push(Refusal::UnknownKey {
                layer: layer.to_string(),
                kind:  kind.clone(),
                field: None,
                key:   k.to_string(),
            });
        }
        let fields = t.get("field").and_then(|f| f.as_array_of_tables());
        for f in fields.into_iter().flat_map(|a| a.iter()) {
            let name = f.get("name").and_then(|v| v.as_str()).map(String::from);
            for (k, _) in f.iter().filter(|(k, _)| !field_keys.contains(k)) {
                out.push(Refusal::UnknownKey {
                    layer: layer.to_string(),
                    kind:  kind.clone(),
                    field: name.clone(),
                    key:   k.to_string(),
                });
            }
        }
    }
    out
}

/// A kind's name as the one place names are folded spells it: a hyphen is an underscore.
pub fn fold_name(name: &str) -> String {
    name.replace('-', "_")
}

/// One name of the standard: a lowercase letter, then lowercase letters, digits and `_`.
pub fn is_name(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some('a' ..= 'z')) && c.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

/// A row's key: one or more names joined `::`.
pub fn is_key(s: &str) -> bool {
    s.split("::").all(is_name)
}

/// A field of a kind, after the layers are folded and checked.
#[derive(Clone, Debug)]
pub struct FieldDef {
    pub name:     String,
    pub ty:       Type,
    pub required: bool,
    pub values:   Vec<String>,
    pub min:      Option<i64>,
    pub max:      Option<i64>,
}

/// A kind, after the layers are folded and checked.
#[derive(Clone, Debug)]
pub struct Kind {
    pub name:           String,
    pub fields:         Vec<FieldDef>,
    pub path:           Vec<String>,
    pub console_direct: bool,
}

impl Kind {
    pub fn field(&self, name: &str) -> Option<&FieldDef> {
        self.fields.iter().find(|f| f.name == name)
    }
}

/// The kinds table: every kind the layers declare, folded, and nothing written by hand. Its
/// only constructor reads declaration layers.
#[derive(Debug)]
pub struct Kinds {
    kinds: Vec<Kind>,
}

impl Kinds {
    /// The kinds of `layers`, lowest first, with the shipped kinds below them all.
    pub fn with_builtins(layers: &[Layer<'_>]) -> (Kinds, Vec<Refusal>) {
        let mut all = vec![Layer {
            label: "(the shipped kinds)",
            text:  BUILTINS,
        }];
        all.extend(layers.iter().map(|l| {
            Layer {
                label: l.label,
                text:  l.text,
            }
        }));
        Kinds::declare(&all)
    }

    fn declare(layers: &[Layer<'_>]) -> (Kinds, Vec<Refusal>) {
        let mut refusals = Vec::new();
        let mut folded: Vec<KindDecl> = Vec::new();
        let rules = match (
            stack(Shape::Scalar),
            stack(Shape::List),
            stack(Shape::Tables),
        ) {
            (Ok(scalar), Ok(list), Ok(tables)) => {
                Rules {
                    scalar,
                    list,
                    tables,
                }
            },
            (s, l, t) => {
                let why = format!(
                    "the stack's merge rule refuses a shape a declaration has: {s:?} {l:?} {t:?}"
                );
                return (
                    Kinds {
                        kinds: Vec::new(),
                    },
                    vec![Refusal::DeclarationUnread {
                        layer: "(every layer)".into(),
                        why,
                    }],
                );
            },
        };
        for layer in layers {
            refusals.extend(unknown_keys(layer.label, layer.text));
            let read: LayerText = match toml_edit::de::from_str(layer.text) {
                Ok(r) => r,
                Err(e) => {
                    refusals.push(Refusal::DeclarationUnread {
                        layer: layer.label.to_string(),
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
                        key:   d.key.clone(),
                        layer: layer.label.to_string(),
                    });
                    continue;
                }
                let key = d.key.clone();
                match folded.iter_mut().find(|k| k.key == d.key) {
                    Some(lower) => {
                        if let Err(answer) = fold(&rules, lower, d) {
                            refusals.push(Refusal::Declaration {
                                kind: key,
                                what: format!("the stack's merge rule answers {answer:?} for a key that holds one value, in layer `{}`", layer.label),
                            });
                        }
                    },
                    None => folded.push(d),
                }
            }
        }
        let names: BTreeSet<String> = folded.iter().map(|k| k.key.clone()).collect();
        let mut kinds = Vec::new();
        for d in folded {
            match check(&d, &names) {
                Ok(k) => kinds.push(k),
                Err(mut r) => refusals.append(&mut r),
            }
        }
        (
            Kinds {
                kinds,
            },
            refusals,
        )
    }

    pub fn get(&self, name: &str) -> Option<&Kind> {
        self.kinds.iter().find(|k| k.name == name)
    }

    /// The declared kind nearest `name` by edit distance, where one is within two edits.
    pub fn nearest(&self, name: &str) -> Option<String> {
        self.kinds
            .iter()
            .map(|k| (distance(&k.name, name), &k.name))
            .filter(|(d, _)| *d <= 2)
            .min()
            .map(|(_, n)| n.clone())
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.kinds.iter().map(|k| k.name.as_str())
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

/// Every check a declaration takes, once, on the folded declaration.
fn check(d: &KindDecl, names: &BTreeSet<String>) -> Result<Kind, Vec<Refusal>> {
    let mut out = Vec::new();
    let refuse = |what: String| {
        Refusal::Declaration {
            kind: d.key.clone(),
            what,
        }
    };
    if !is_name(&d.key) {
        out.push(refuse(format!("`{}` is no name of the standard", d.key)));
    }
    let mut fields = Vec::new();
    for f in &d.field {
        if f.name == "id" {
            out.push(refuse(
                "declares a field `id`, which is the key every carrier spells".to_string(),
            ));
            continue;
        }
        let Some(spelled) = &f.ty else {
            out.push(refuse(format!(
                "field `{}` has no `type` in any layer",
                f.name
            )));
            continue;
        };
        let Some(ty) = Type::parse(spelled, |k| names.contains(k)) else {
            out.push(refuse(format!("field `{}` has type `{spelled}`, which is neither one of {SCALARS:?} nor a declared kind", f.name)));
            continue;
        };
        if (f.min.is_some() || f.max.is_some()) && ty.scalar != Scalar::Integer {
            out.push(refuse(format!(
                "field `{}` of type `{ty}` has a bound, which only an integer takes",
                f.name
            )));
        }
        if let (Some(lo), Some(hi)) = (f.min, f.max)
            && lo > hi
        {
            out.push(refuse(format!(
                "field `{}` has `min` {lo} above `max` {hi}",
                f.name
            )));
        }
        for v in f.values.iter().flatten() {
            let fits = match ty.scalar {
                Scalar::Integer => {
                    v.parse::<i64>()
                        .is_ok_and(|n| f.min.is_none_or(|m| n >= m) && f.max.is_none_or(|m| n <= m))
                },
                Scalar::Boolean => v == "true" || v == "false",
                Scalar::String | Scalar::Ref => true,
                Scalar::Row(_) => is_key(v),
                Scalar::Date | Scalar::Time | Scalar::Datetime | Scalar::Span => {
                    crate::typing::typed_scalar(&ty.scalar, &crate::Raw::Str(v.clone())).is_ok()
                },
            };
            if !fits {
                out.push(refuse(format!(
                    "field `{}` lists `{v}`, which no `{ty}` holds",
                    f.name
                )));
            }
        }
        fields.push(FieldDef {
            name: f.name.clone(),
            ty,
            required: f.required.unwrap_or(false),
            values: f.values.clone().unwrap_or_default(),
            min: f.min,
            max: f.max,
        });
    }
    let path: Vec<String> = d
        .path
        .as_deref()
        .map(|p| p.split("::").map(String::from).collect())
        .unwrap_or_default();
    for p in &path {
        match fields.iter().find(|f| &f.name == p) {
            Some(FieldDef {
                ty:
                    Type {
                        scalar: Scalar::Row(_),
                        list: false,
                    },
                ..
            }) => {},
            _ => {
                out.push(refuse(format!(
                    "`path` names `{p}`, which is no field holding one row"
                )))
            },
        }
    }
    for (key, named) in [("value_field", &d.value_field), ("group_by", &d.group_by)] {
        if let Some(n) = named
            && !fields.iter().any(|f| &f.name == n)
        {
            out.push(refuse(format!(
                "`{key}` names `{n}`, which the kind does not declare"
            )));
        }
    }
    if out.is_empty() {
        Ok(Kind {
            name: d.key.clone(),
            fields,
            path,
            console_direct: d.console_direct.unwrap_or(false),
        })
    } else {
        Err(out)
    }
}

/// The names of every field each kind declares, for a reader that wants them by kind.
pub fn fields_by_kind(kinds: &Kinds) -> BTreeMap<String, Vec<String>> {
    kinds
        .kinds
        .iter()
        .map(|k| {
            (
                k.name.clone(),
                k.fields.iter().map(|f| f.name.clone()).collect(),
            )
        })
        .collect()
}
