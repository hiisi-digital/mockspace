//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A row's expressions answered, each typed against its field.

use std::collections::BTreeMap;

use super::{Resolver, Target};
use crate::typed::{
    Expr,
    Field,
    Misfit,
    Origin,
    Refusal,
    Resolved,
    RowRef,
    Scalar,
    Type,
    Unresolved,
    Value,
};

/// `row`'s fields, each answered.
pub(super) fn answer<'r>(
    r: &Resolver<'r>,
    row: RowRef<'r>,
) -> Result<BTreeMap<String, Value<Resolved>>, Vec<Refusal>> {
    let mut out = BTreeMap::new();
    let mut refused = Vec::new();
    for name in row.fields().keys() {
        match field(r, row, name, &mut Vec::new()) {
            Ok(v) => {
                out.insert(name.clone(), v);
            },
            Err(mut why) => refused.append(&mut why),
        }
    }
    if refused.is_empty() { Ok(out) } else { Err(refused) }
}

/// Where a refusal about one field of a row points, and what it names.
struct At<'a, 'r> {
    row:   RowRef<'r>,
    field: &'a str,
}

impl At<'_, '_> {
    fn kind(&self) -> String {
        self.row.id().kind().to_string()
    }

    fn key(&self) -> String {
        self.row.id().key().to_string()
    }

    fn wrong(&self, declared: &Type, answered: String) -> Vec<Refusal> {
        vec![Refusal::AnswerOfWrongType {
            kind: self.kind(),
            key: self.key(),
            field: self.field.to_string(),
            declared: declared.to_string(),
            answered,
            place: self.row.place().clone(),
        }]
    }

    fn misfit(&self, decl: &Field, m: Misfit) -> Vec<Refusal> {
        let (kind, key, field, place) = (
            self.kind(),
            self.key(),
            self.field.to_string(),
            self.row.place().clone(),
        );
        vec![match m {
            Misfit::OutOfBounds(value) => {
                Refusal::OutOfBounds {
                    kind,
                    key,
                    field,
                    value,
                    place,
                }
            },
            Misfit::NotInSet(value) => {
                Refusal::NotInSet {
                    kind,
                    key,
                    field,
                    value,
                    place,
                }
            },
            Misfit::Type | Misfit::Expression(_) => {
                return self.wrong(&decl.ty, "a value outside its type".to_string());
            },
        }]
    }
}

/// Field `name` of `row`, answered and held to its bounds and set. `on_the_way` is the fields
/// being answered, outermost first, which a field met again closes into a cycle.
fn field<'r>(
    r: &Resolver<'r>,
    row: RowRef<'r>,
    name: &str,
    on_the_way: &mut Vec<String>,
) -> Result<Value<Resolved>, Vec<Refusal>> {
    let here = format!("{}::{name}", row.id().path());
    let at = At {
        row,
        field: name,
    };
    if on_the_way.contains(&here) {
        let mut through = on_the_way.clone();
        through.push(here);
        return Err(vec![Refusal::ExpressionCycle {
            kind: at.kind(),
            key: at.key(),
            field: name.to_string(),
            through,
            place: row.place().clone(),
        }]);
    }
    let (Some(decl), Some(value)) = (row.kind().and_then(|k| k.field(name)), row.field(name))
    else {
        return Err(vec![Refusal::UnresolvedExpression {
            kind:  at.kind(),
            key:   at.key(),
            field: name.to_string(),
            expr:  here,
            why:   "the field is not written on the row".to_string(),
            place: row.place().clone(),
        }]);
    };
    on_the_way.push(here);
    let answered = value_of(r, &at, decl, value, on_the_way);
    on_the_way.pop();
    let answered = answered?;
    decl.hold(&answered, |m| Some(m.text()))
        .map_err(|m| at.misfit(decl, m))?;
    Ok(answered)
}

/// A field's value answered: a literal carried over, an expression or a list's members answered.
fn value_of<'r>(
    r: &Resolver<'r>,
    at: &At<'_, 'r>,
    decl: &Field,
    value: &Value<Unresolved>,
    on_the_way: &mut Vec<String>,
) -> Result<Value<Resolved>, Vec<Refusal>> {
    match value {
        Value::Expr(e) => expression(r, at, &decl.ty, e, on_the_way),
        Value::List(items) => {
            let member = Type {
                scalar: decl.ty.scalar.clone(),
                list:   false,
            };
            items
                .iter()
                .map(|m| {
                    match m {
                        Value::Expr(e) => expression(r, at, &member, e, on_the_way),
                        other => literal(other).ok_or_else(|| at.wrong(&member, other.text())),
                    }
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Value::List)
        },
        other => literal(other).ok_or_else(|| at.wrong(&decl.ty, other.text())),
    }
}

/// A value holding no expression, carried over; `None` where it holds one.
fn literal(v: &Value<Unresolved>) -> Option<Value<Resolved>> {
    Some(match v {
        Value::String(s) => Value::String(s.clone()),
        Value::Integer(n) => Value::Integer(*n),
        Value::Boolean(b) => Value::Boolean(*b),
        Value::Date(d) => Value::Date(*d),
        Value::Time(t) => Value::Time(*t),
        Value::Datetime(d) => Value::Datetime(*d),
        Value::Span(s) => Value::Span(s.clone()),
        Value::Ref(s) => Value::Ref(s.clone()),
        Value::Row(s) => Value::Row(s.clone()),
        Value::List(items) => Value::List(items.iter().map(literal).collect::<Option<_>>()?),
        Value::Expr(_) => return None,
    })
}

/// What `e`, in a field of type `ty`, answers.
fn expression<'r>(
    r: &Resolver<'r>,
    at: &At<'_, 'r>,
    ty: &Type,
    e: &Expr,
    on_the_way: &mut Vec<String>,
) -> Result<Value<Resolved>, Vec<Refusal>> {
    let from = at.row.id().origin();
    let target = r.resolve(from, e.text()).map_err(|miss| {
        vec![Refusal::UnresolvedExpression {
            kind:  at.kind(),
            key:   at.key(),
            field: at.field.to_string(),
            expr:  e.text().to_string(),
            why:   miss.to_string(),
            place: at.row.place().clone(),
        }]
    })?;
    match target {
        Target::Field(row, name) => {
            let source = row
                .kind()
                .and_then(|k| k.field(&name))
                .map(|f| f.ty.clone());
            if source.as_ref() != Some(ty) {
                let said = source.map(|t| t.to_string()).unwrap_or_default();
                return Err(at.wrong(
                    ty,
                    format!("the field `{}::{name}` of type `{said}`", row.id().path()),
                ));
            }
            field(r, row, &name, on_the_way)
        },
        Target::Row(row) => {
            row_value(r, from, ty, row)
                .ok_or_else(|| at.wrong(ty, format!("the row `{}`", row.id().path())))
        },
        Target::Space(origin) => {
            let name = r
                .spaces()
                .name_of(&origin)
                .map(ToString::to_string)
                .unwrap_or_default();
            match (ty.list, &ty.scalar) {
                (false, Scalar::Ref) => Ok(Value::Ref(name)),
                _ => Err(at.wrong(ty, format!("the space `{name}`"))),
            }
        },
        Target::Citing(rows) => {
            let member = Type {
                scalar: ty.scalar.clone(),
                list:   false,
            };
            let all: Option<Vec<_>> = ty
                .list
                .then(|| {
                    rows.iter()
                        .map(|c| row_value(r, from, &member, c.row))
                        .collect()
                })
                .flatten();
            all.map(Value::List)
                .ok_or_else(|| at.wrong(ty, format!("{} rows citing a row", rows.len())))
        },
    }
}

/// A row as a value of the one-member type `ty`, written in `from`: its id as a path in a `ref`
/// field, its key in a field typed as its kind in its own space.
fn row_value(
    r: &Resolver<'_>,
    from: &Origin,
    ty: &Type,
    row: RowRef<'_>,
) -> Option<Value<Resolved>> {
    if ty.list {
        return None;
    }
    match &ty.scalar {
        Scalar::Ref if row.id().origin() == from => Some(Value::Ref(row.id().path().to_string())),
        Scalar::Ref => {
            let space = r.spaces().name_of(row.id().origin())?;
            Some(Value::Ref(format!("{space}::{}", row.id().path())))
        },
        Scalar::Row(kind) if kind == row.id().kind() && row.id().origin() == from => {
            Some(Value::Row(row.id().key().to_string()))
        },
        _ => None,
    }
}
