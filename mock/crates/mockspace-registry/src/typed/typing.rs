//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one place a raw value becomes a typed one.

use super::kinds::Field;
use super::raw::{Moment, Raw, moment_of_text};
use super::value::{Date, Datetime, Expr, Scalar, Span, Time, Type, Unresolved, Value};

/// Why a raw value is no value of its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Misfit {
    /// Another type, or a value its type does not hold: a date no calendar has, a span with no
    /// part, a key that is no path of names.
    Type,
    /// A whole value in braces whose inside does not parse, with the parser's reason.
    Expression(String),
    /// An integer outside the field's `min` and `max`.
    OutOfBounds(i64),
    /// A value outside the field's closed set, as its text.
    NotInSet(String),
}

/// A row's key: one or more names of the standard joined `::`.
pub(crate) fn is_key(s: &str) -> bool {
    mockspace_refnames::standard_names(s).is_some()
}

impl Type {
    /// A value of this type from what the form wrote, or why not. A whole value in one pair of
    /// double braces is an expression in a field of any type; a list takes an array whose
    /// members are each a literal or an expression, or one expression for the whole list.
    pub(crate) fn typed(&self, raw: &Raw) -> Result<Value<Unresolved>, Misfit> {
        if let Some(e) = expression(raw) {
            return e;
        }
        if !self.list {
            return typed_scalar(&self.scalar, raw);
        }
        let Raw::Array(items) = raw else { return Err(Misfit::Type) };
        items
            .iter()
            .map(|i| expression(i).unwrap_or_else(|| typed_scalar(&self.scalar, i)))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::List)
    }
}

impl Field {
    /// A value of this field from what the form wrote, or why not: its type, then its bounds and
    /// its closed set over each member. An expression is held to neither until it is answered.
    pub(crate) fn typed(&self, raw: &Raw) -> Result<Value<Unresolved>, Misfit> {
        self.typed_as(&self.ty, raw)
    }

    /// As [`Field::typed`], against `ty` in place of the field's own type: a listed value is typed
    /// as one member.
    pub(crate) fn typed_as(&self, ty: &Type, raw: &Raw) -> Result<Value<Unresolved>, Misfit> {
        let v = ty.typed(raw)?;
        self.hold(&v, |m| (!matches!(m, Value::Expr(_))).then(|| m.text()))?;
        Ok(v)
    }

    /// Whether `v` keeps the field's bounds and its closed set over each member: the one check of
    /// both, for a value as written and for an expression's answer. `text` is a member as the set
    /// lists it, `None` for a member the set does not judge.
    pub(crate) fn hold<X>(
        &self,
        v: &Value<X>,
        text: impl Fn(&Value<X>) -> Option<String>,
    ) -> Result<(), Misfit> {
        let members = match v {
            Value::List(items) => items.iter().collect(),
            one => vec![one],
        };
        for m in members {
            if let Value::Integer(n) = m
                && (self.min.is_some_and(|lo| *n < lo) || self.max.is_some_and(|hi| *n > hi))
            {
                return Err(Misfit::OutOfBounds(*n));
            }
            if let Some(t) = text(m).filter(|_| !self.values.is_empty())
                && !self.values.contains(&t)
            {
                return Err(Misfit::NotInSet(t));
            }
        }
        Ok(())
    }
}

/// The expression a whole value is, where it is one. Braces among other text are no expression.
fn expression(raw: &Raw) -> Option<Result<Value<Unresolved>, Misfit>> {
    let Raw::Str(s) = raw else { return None };
    Expr::of(s).map(|e| e.map(Value::Expr).map_err(Misfit::Expression))
}

/// A value of the scalar `s` from what the form wrote. A moment may be written as the form's own
/// date and time or as text in the same form; nothing else converts.
fn typed_scalar(s: &Scalar, raw: &Raw) -> Result<Value<Unresolved>, Misfit> {
    let moment = |raw: &Raw| -> Option<Moment> {
        match raw {
            Raw::Moment(m) => Some(m.clone()),
            Raw::Str(t) => moment_of_text(t),
            _ => None,
        }
    };
    let date = |d: Option<(u16, u8, u8)>| {
        d.and_then(|(y, m, d)| Date::new(y, m, d))
            .ok_or(Misfit::Type)
    };
    let time = |t: Option<(u8, u8, u8, u32)>| {
        t.and_then(|(h, m, s, n)| Time::new(h, m, s, n))
            .ok_or(Misfit::Type)
    };
    Ok(match (s, raw) {
        (Scalar::String, Raw::Str(t)) => Value::String(t.clone()),
        (Scalar::Integer, Raw::Int(n)) => Value::Integer(*n),
        (Scalar::Boolean, Raw::Bool(b)) => Value::Boolean(*b),
        (Scalar::Ref, Raw::Str(t)) if !t.trim().is_empty() => Value::Ref(t.clone()),
        (Scalar::Row(_), Raw::Str(t)) if is_key(t) => Value::Row(t.clone()),
        (Scalar::Span, Raw::Str(t)) => Value::Span(Span::parse(t).ok_or(Misfit::Type)?),
        (Scalar::Date, r) => {
            match moment(r) {
                Some(Moment {
                    date: d @ Some(_),
                    time: None,
                    offset: None,
                }) => Value::Date(date(d)?),
                _ => return Err(Misfit::Type),
            }
        },
        (Scalar::Time, r) => {
            match moment(r) {
                Some(Moment {
                    date: None,
                    time: t @ Some(_),
                    offset: None,
                }) => Value::Time(time(t)?),
                _ => return Err(Misfit::Type),
            }
        },
        (Scalar::Datetime, r) => {
            match moment(r) {
                Some(Moment {
                    date: d @ Some(_),
                    time: t @ Some(_),
                    offset,
                }) => Value::Datetime(Datetime::new(date(d)?, time(t)?, offset)),
                _ => return Err(Misfit::Type),
            }
        },
        _ => return Err(Misfit::Type),
    })
}

#[cfg(test)]
#[path = "typing_tests.rs"]
mod tests;
