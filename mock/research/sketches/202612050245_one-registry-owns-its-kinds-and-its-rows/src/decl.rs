//! Declarations of kinds, read from the layers of a config, folded by the stack's merge rule,
//! and checked once into the kinds table.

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
#[serde(default, deny_unknown_fields)]
struct RegistryPart {
    namespace: Vec<KindDecl>,
}

/// `[[registry.namespace]]`. The struct is the one list of the keys a kind takes: a key it
/// does not name refuses the layer, naming the key. Every key but `key` is optional, so a
/// layer can say a key or leave it to the layer below.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct KindDecl {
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
#[serde(deny_unknown_fields)]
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

/// A key holding one value: the higher layer's, by the stack's merge rule.
fn scalar<T>(lower: &mut Option<T>, higher: Option<T>) {
    let Some(h) = higher else { return };
    if lower.is_none() {
        *lower = Some(h);
        return;
    }
    match meet(Shape::Scalar, Shape::Scalar, false) {
        Outcome::Ok(Meet::Over) => *lower = Some(h),
        _ => unreachable!("the stack's rule puts a scalar over a scalar"),
    }
}

/// A key holding a list of values: the higher layer's items after the lower's, once each.
fn list(lower: &mut Option<Vec<String>>, higher: Option<Vec<String>>) {
    let Some(h) = higher else { return };
    let Some(l) = lower else {
        *lower = Some(h);
        return;
    };
    match meet(Shape::List, Shape::List, false) {
        Outcome::Ok(Meet::Append) => {
            for v in h {
                if !l.contains(&v) {
                    l.push(v);
                }
            }
        },
        _ => unreachable!("the stack's rule appends a list to a list"),
    }
}

/// An array of tables keyed by a name inside each entry: appended by the stack's rule, then
/// the entries sharing a name folded, the lower first, each key by its own shape.
fn fields(lower: &mut Vec<FieldDecl>, higher: Vec<FieldDecl>) {
    match meet(Shape::Tables, Shape::Tables, false) {
        Outcome::Ok(Meet::Append) => {},
        _ => unreachable!("the stack's rule appends tables to tables"),
    }
    for h in higher {
        match lower.iter_mut().find(|l| l.name == h.name) {
            None => lower.push(h),
            Some(l) => {
                scalar(&mut l.ty, h.ty);
                scalar(&mut l.required, h.required);
                scalar(&mut l.description, h.description);
                scalar(&mut l.visibility, h.visibility);
                list(&mut l.values, h.values);
                scalar(&mut l.min, h.min);
                scalar(&mut l.max, h.max);
            },
        }
    }
}

fn fold(lower: &mut KindDecl, h: KindDecl) {
    scalar(&mut lower.title, h.title);
    scalar(&mut lower.description, h.description);
    scalar(&mut lower.value_field, h.value_field);
    scalar(&mut lower.group_by, h.group_by);
    scalar(&mut lower.console_direct, h.console_direct);
    scalar(&mut lower.path, h.path);
    fields(&mut lower.field, h.field);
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
        for layer in layers {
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
                match folded.iter_mut().find(|k| k.key == d.key) {
                    Some(lower) => fold(lower, d),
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
                    crate::registry::typed_scalar(&ty.scalar, &crate::Raw::Str(v.clone())).is_ok()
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
