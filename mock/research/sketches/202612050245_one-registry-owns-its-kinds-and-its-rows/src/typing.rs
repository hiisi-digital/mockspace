//! The one place a raw row becomes a typed one, against the kinds table.

use std::collections::BTreeMap;

use crate::carrier::{Carrier, Moment, Place, Raw, RawRow};
use crate::decl::{Kinds, fold_name, is_key};
use crate::registry::Refusal;
use crate::value::{Date, Datetime, Expr, Scalar, Span, Time, Type, Unresolved, Value};

/// A row as typed: its kind, its key and its fields.
pub(crate) type Typed = (String, String, BTreeMap<String, Value<Unresolved>>);

/// What typing a raw row gave: the row, or its refusals and, where the kind and key were
/// readable, its kind and key, which the rules over the whole set still count.
pub(crate) enum Outcome {
    Row(Typed),
    Refused {
        id:       Option<(String, String)>,
        refusals: Vec<Refusal>,
    },
}

pub(crate) fn type_row(kinds: &Kinds, raw: RawRow) -> Outcome {
    let place = raw.place.clone();
    let name = fold_name(&raw.kind);
    let Some(kind) = kinds.get(&name) else {
        let r = Refusal::UndeclaredKind {
            nearest: kinds.nearest(&name),
            kind: raw.kind,
            place,
        };
        return Outcome::Refused {
            id:       None,
            refusals: vec![r],
        };
    };
    let key = match raw.id {
        None => {
            return Outcome::Refused {
                id:       None,
                refusals: vec![Refusal::MissingId {
                    kind: name,
                    place,
                }],
            };
        },
        Some(Raw::Str(s)) if is_key(&s) => s,
        Some(other) => {
            let key = match other {
                Raw::Str(s) => s,
                other => format!("{other:?}"),
            };
            return Outcome::Refused {
                id:       None,
                refusals: vec![Refusal::MalformedKey {
                    kind: name,
                    key,
                    place,
                }],
            };
        },
    };
    let mut out = Vec::new();
    let mut fields = BTreeMap::new();
    let at = |field: &str| (name.clone(), key.clone(), field.to_string(), place.clone());
    for (field, value) in raw.fields {
        let (kind_n, key_n, field_n, place_n) = at(&field);
        if fields.contains_key(&field) || out.iter().any(|r| names_field(r, &field)) {
            out.push(Refusal::DuplicateField {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
            continue;
        }
        if kind.path.contains(&field) {
            out.push(Refusal::FoldedFieldWritten {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
            continue;
        }
        let Some(def) = kind.field(&field) else {
            out.push(Refusal::UndeclaredField {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
            continue;
        };
        match typed(&def.ty, &value) {
            Ok(v) => {
                let mut fine = true;
                for member in members(&v) {
                    if let Value::Integer(n) = member
                        && (def.min.is_some_and(|m| *n < m) || def.max.is_some_and(|m| *n > m))
                    {
                        out.push(Refusal::OutOfBounds {
                            kind:  kind_n.clone(),
                            key:   key_n.clone(),
                            field: field_n.clone(),
                            value: *n,
                            place: place_n.clone(),
                        });
                        fine = false;
                    }
                    if !def.values.is_empty()
                        && !matches!(member, Value::Expr(_))
                        && !def.values.contains(&member.text())
                    {
                        out.push(Refusal::NotInSet {
                            kind:  kind_n.clone(),
                            key:   key_n.clone(),
                            field: field_n.clone(),
                            value: member.text(),
                            place: place_n.clone(),
                        });
                        fine = false;
                    }
                }
                if fine {
                    fields.insert(field, v);
                }
            },
            Err(Wrong::Type) => {
                out.push(Refusal::WrongType {
                    kind:     kind_n,
                    key:      key_n,
                    field:    field_n,
                    declared: def.ty.to_string(),
                    written:  crate::carrier::toml_of(&value),
                    place:    place_n,
                })
            },
            Err(Wrong::Expression(why)) => {
                out.push(Refusal::MalformedExpression {
                    kind: kind_n,
                    key: key_n,
                    field: field_n,
                    why,
                    place: place_n,
                })
            },
        }
    }
    for def in &kind.fields {
        let named = fields.contains_key(&def.name) || out.iter().any(|r| names_field(r, &def.name));
        if def.required && !kind.path.contains(&def.name) && !named {
            let (kind_n, key_n, field_n, place_n) = at(&def.name);
            out.push(Refusal::MissingField {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
        }
    }
    if out.is_empty() {
        Outcome::Row((name, key, fields))
    } else {
        Outcome::Refused {
            id:       Some((name, key)),
            refusals: out,
        }
    }
}

fn names_field(r: &Refusal, name: &str) -> bool {
    match r {
        Refusal::WrongType {
            field,
            ..
        }
        | Refusal::NotInSet {
            field,
            ..
        }
        | Refusal::OutOfBounds {
            field,
            ..
        }
        | Refusal::MalformedExpression {
            field,
            ..
        } => field == name,
        _ => false,
    }
}

fn members<X>(v: &Value<X>) -> Vec<&Value<X>> {
    match v {
        Value::List(items) => items.iter().collect(),
        other => vec![other],
    }
}

pub(crate) enum Wrong {
    Type,
    Expression(String),
}

/// A whole value written as one `{{ }}`, in a field of any type, `string` included, is an
/// expression. Braces among other text in a `string` field are templating, and the value is
/// text.
fn expression(raw: &Raw) -> Option<Result<Value<Unresolved>, Wrong>> {
    let Raw::Str(s) = raw else { return None };
    Expr::of(s).map(|e| e.map(Value::Expr).map_err(Wrong::Expression))
}

/// A value of `ty` from what the form wrote, or why not. A list takes an array, each member a
/// literal or an expression, or one expression for the whole list.
fn typed(ty: &Type, raw: &Raw) -> Result<Value<Unresolved>, Wrong> {
    if let Some(e) = expression(raw).filter(|_| {
        !(cfg!(feature = "text_fields_hold_no_expression")
            && ty.scalar == Scalar::String
            && !ty.list)
    }) {
        return e;
    }
    if !ty.list {
        return typed_scalar(&ty.scalar, raw);
    }
    let Raw::Array(items) = raw else { return Err(Wrong::Type) };
    items
        .iter()
        .map(|i| expression(i).unwrap_or_else(|| typed_scalar(&ty.scalar, i)))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::List)
}

/// A value of the scalar `s` from what the form wrote. A moment may be written as the form's
/// own date and time or as text in the same form; nothing else converts.
pub(crate) fn typed_scalar(s: &Scalar, raw: &Raw) -> Result<Value<Unresolved>, Wrong> {
    let moment = |raw: &Raw| -> Option<Moment> {
        match raw {
            Raw::Moment(m) => Some(m.clone()),
            Raw::Str(t) => moment_of_text(t),
            _ => None,
        }
    };
    let date = |d: Option<(u16, u8, u8)>| d.and_then(|(y, m, d)| Date::new(y, m, d));
    let time = |t: Option<(u8, u8, u8, u32)>| t.and_then(|(h, m, s, n)| Time::new(h, m, s, n));
    let v = match (s, raw) {
        (Scalar::String, Raw::Str(t)) => Value::String(t.clone()),
        (Scalar::Integer, Raw::Int(n)) => Value::Integer(*n),
        (Scalar::Boolean, Raw::Bool(b)) => Value::Boolean(*b),
        (Scalar::Ref, Raw::Str(t)) if !t.trim().is_empty() => Value::Ref(t.clone()),
        (Scalar::Row(_), Raw::Str(t)) if is_key(t) => Value::Row(t.clone()),
        (Scalar::Span, Raw::Str(t)) => Value::Span(Span::parse(t).ok_or(Wrong::Type)?),
        (Scalar::Date, r) => {
            match moment(r) {
                Some(Moment {
                    date: d @ Some(_),
                    time: None,
                    offset: None,
                }) => Value::Date(date(d).ok_or(Wrong::Type)?),
                _ => return Err(Wrong::Type),
            }
        },
        (Scalar::Time, r) => {
            match moment(r) {
                Some(Moment {
                    date: None,
                    time: t @ Some(_),
                    offset: None,
                }) => Value::Time(time(t).ok_or(Wrong::Type)?),
                _ => return Err(Wrong::Type),
            }
        },
        (Scalar::Datetime, r) => {
            match moment(r) {
                Some(Moment {
                    date: d @ Some(_),
                    time: t @ Some(_),
                    offset,
                }) => {
                    Value::Datetime(Datetime::new(
                        date(d).ok_or(Wrong::Type)?,
                        time(t).ok_or(Wrong::Type)?,
                        offset,
                    ))
                },
                _ => return Err(Wrong::Type),
            }
        },
        _ => return Err(Wrong::Type),
    };
    Ok(v)
}

/// A moment written as text, read by the same TOML reader a moment written bare is.
fn moment_of_text(t: &str) -> Option<Moment> {
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_digit() || "-:T .Z+".contains(c))
    {
        return None;
    }
    let doc = format!("[[m]]\nid = \"m\"\nv = {}\n", t.replacen(' ', "T", 1));
    let carried = crate::carrier::Table.read("(text)", doc.as_bytes());
    match carried.rows.first()?.fields.first()? {
        (_, Raw::Moment(m)) => Some(m.clone()),
        _ => None,
    }
}

/// Where a typed row was read, for its caller.
pub(crate) fn place_of(raw: &RawRow) -> Place {
    raw.place.clone()
}
