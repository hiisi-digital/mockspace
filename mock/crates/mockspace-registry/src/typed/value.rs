//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a field holds: the fixed set of types, the values of each, and the one text projection.

use core::fmt;

/// What a field may be declared to hold, before `[]`.
///
/// The engine's own vocabulary, fixed here where it is declared. A kind of content is never a
/// member: it is a declared kind, and a field holding one of its rows is `Row`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scalar {
    String,
    Integer,
    Boolean,
    Date,
    Time,
    Datetime,
    Span,
    Ref,
    /// A row of the kind named.
    Row(String),
}

/// The names of the fixed scalars, as a declaration spells them. One list, read by
/// [`Type::parse`] and by every test that runs over every type.
pub const SCALARS: &[&str] =
    &["string", "integer", "boolean", "date", "time", "datetime", "span", "ref"];

/// A declared type: a scalar, or a list of one, written with `[]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    pub scalar: Scalar,
    pub list:   bool,
}

impl Type {
    /// The type `spelled` names, where `is_kind` says which folded names are declared kinds. `None`
    /// where it names neither a scalar of the fixed set nor a declared kind.
    pub fn parse(spelled: &str, is_kind: impl Fn(&str) -> bool) -> Option<Type> {
        let (name, list) = match spelled.strip_suffix("[]") {
            Some(n) => (n, true),
            None => (spelled, false),
        };
        let scalar = match name {
            "string" => Scalar::String,
            "integer" => Scalar::Integer,
            "boolean" => Scalar::Boolean,
            "date" => Scalar::Date,
            "time" => Scalar::Time,
            "datetime" => Scalar::Datetime,
            "span" => Scalar::Span,
            "ref" => Scalar::Ref,
            // A kind is named as its key is folded, so a type written with the key as declared
            // names the same kind.
            k => {
                let kind = super::decl::fold_name(k);
                if !is_kind(&kind) {
                    return None;
                }
                Scalar::Row(kind)
            },
        };
        Some(Type {
            scalar,
            list,
        })
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match &self.scalar {
            Scalar::String => "string",
            Scalar::Integer => "integer",
            Scalar::Boolean => "boolean",
            Scalar::Date => "date",
            Scalar::Time => "time",
            Scalar::Datetime => "datetime",
            Scalar::Span => "span",
            Scalar::Ref => "ref",
            Scalar::Row(k) => k,
        };
        write!(f, "{name}{}", if self.list { "[]" } else { "" })
    }
}

/// A date of the calendar, held only once it is one: `2026-02-31` does not build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year:  u16,
    month: u8,
    day:   u8,
}

impl Date {
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Date> {
        let leap =
            (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        if day == 0 || day > days {
            return None;
        }
        Some(Date {
            year,
            month,
            day,
        })
    }
}

/// A time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    hour:       u8,
    minute:     u8,
    second:     u8,
    nanosecond: u32,
}

impl Time {
    pub const fn new(hour: u8, minute: u8, second: u8, nanosecond: u32) -> Option<Time> {
        if hour > 23 || minute > 59 || second > 59 || nanosecond > 999_999_999 {
            return None;
        }
        Some(Time {
            hour,
            minute,
            second,
            nanosecond,
        })
    }
}

/// A date and a time, with an offset in minutes where the moment is fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Datetime {
    date:   Date,
    time:   Time,
    offset: Option<i16>,
}

impl Datetime {
    pub const fn new(date: Date, time: Time, offset: Option<i16>) -> Datetime {
        Datetime {
            date,
            time,
            offset,
        }
    }
}

/// A length of time, as ISO 8601 writes it. The text is kept, so the projection gives back
/// what was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    text: String,
}

impl Span {
    /// `P3D`, `PT1H30M`, `P1W`: at least one part, each unit once and in order, `T` only before
    /// a part of the day, a fraction only on the seconds.
    pub fn parse(text: &str) -> Option<Span> {
        let rest = text.strip_prefix('P')?;
        let (date, time) = match rest.split_once('T') {
            Some((d, t)) if !t.is_empty() => (d, Some(t)),
            Some(_) => return None,
            None => (rest, None),
        };
        let d = span_parts(date, &['Y', 'M', 'W', 'D'])?;
        let t = match time {
            Some(t) => span_parts(t, &['H', 'M', 'S'])?,
            None => 0,
        };
        (d + t > 0).then(|| {
            Span {
                text: text.to_string(),
            }
        })
    }
}

/// How many parts `s` writes, each a number and one of `units` in their order, or `None`.
fn span_parts(s: &str, units: &[char]) -> Option<usize> {
    let mut at = 0;
    let mut count = 0;
    let mut digits = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            digits.push(c);
            continue;
        }
        let place = units.iter().position(|u| *u == c)?;
        if digits.is_empty() || place < at || (digits.contains('.') && c != 'S') {
            return None;
        }
        at = place + 1;
        count += 1;
        digits.clear();
    }
    digits.is_empty().then_some(count)
}

/// An expression of the reference syntax, written as a whole value in one pair of double
/// braces, held unresolved. Built only once its inside parses as a letkajenkka query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    text: String,
}

impl Expr {
    /// The expression `written` is: `None` where the whole value is not one pair of double
    /// braces, `Some(Err)` with the reason where it is one whose inside does not parse.
    pub fn of(written: &str) -> Option<Result<Expr, String>> {
        let inner = written.trim().strip_prefix("{{")?.strip_suffix("}}")?;
        if inner.contains("{{") || inner.contains("}}") {
            return None;
        }
        let inner = inner.trim();
        Some(match letkajenkka::Query::parse(inner) {
            Ok(_) => {
                Ok(Expr {
                    text: inner.to_string(),
                })
            },
            Err(e) => Err(format!("{e:?}")),
        })
    }

    /// The query, without its braces.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The expression as it is written, in its braces.
    fn written(&self) -> String {
        format!("{{{{ {} }}}}", self.text)
    }
}

/// A row as read: a field may hold an expression the resolver has not answered.
pub type Unresolved = Expr;

/// A row as resolved. It has no value, so a resolved value can hold no expression, and a reader
/// of one matches no such arm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {}

/// What a field holds. `X` is what stands for a value not yet resolved: [`Unresolved`] for a row
/// as read, [`Resolved`] for one the resolver answered, where nothing can stand there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value<X> {
    String(String),
    Integer(i64),
    Boolean(bool),
    Date(Date),
    Time(Time),
    Datetime(Datetime),
    Span(Span),
    /// A citation, written bare.
    Ref(String),
    /// The key of a row of the declared kind, written bare.
    Row(String),
    List(Vec<Value<X>>),
    Expr(X),
}

impl Value<Unresolved> {
    /// The one text projection every renderer and lint view reads: what rendered documents show
    /// today, a list joined with `, `, a moment as written, an expression in its braces.
    pub fn text(&self) -> String {
        self.text_with(&|e: &Expr| e.written())
    }

    /// The one spelling a value is written in, as the value of a TOML key.
    pub fn toml(&self) -> String {
        self.toml_with(&|e: &Expr| e.written())
    }
}

impl Value<Resolved> {
    /// The one text projection, as for a value as read; a resolved value holds no expression.
    pub fn text(&self) -> String {
        self.text_with(&|never: &Resolved| match *never {})
    }

    /// The one spelling a value is written in, as the value of a TOML key.
    pub fn toml(&self) -> String {
        self.toml_with(&|never: &Resolved| match *never {})
    }
}

impl<X> Value<X> {
    fn text_with(&self, spell: &dyn Fn(&X) -> String) -> String {
        match self {
            Value::String(s) | Value::Ref(s) | Value::Row(s) => s.clone(),
            Value::Integer(n) => n.to_string(),
            Value::Boolean(b) => b.to_string(),
            Value::Date(d) => date_text(d),
            Value::Time(t) => time_text(t),
            Value::Datetime(dt) => datetime_text(dt),
            Value::Span(s) => s.text.clone(),
            Value::List(items) => {
                items
                    .iter()
                    .map(|i| i.text_with(spell))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
            Value::Expr(x) => spell(x),
        }
    }

    /// A moment is written as a string in its form, as the rows of a registry write it today, so
    /// a file rewritten reads the same to any reader of it.
    fn toml_with(&self, spell: &dyn Fn(&X) -> String) -> String {
        let quoted = |s: &str| toml_edit::Value::from(s).to_string();
        match self {
            Value::Integer(n) => n.to_string(),
            Value::Boolean(b) => b.to_string(),
            Value::List(items) => {
                format!(
                    "[{}]",
                    items
                        .iter()
                        .map(|i| i.toml_with(spell))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            },
            Value::Expr(x) => quoted(&spell(x)),
            other => quoted(&other.text_with(spell)),
        }
    }

    pub const fn as_integer(&self) -> Option<i64> {
        match self {
            Value::Integer(n) => Some(*n),
            _ => None,
        }
    }

    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    /// The text of a `string`, a citation or a row's key.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) | Value::Ref(s) | Value::Row(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Value<X>]> {
        match self {
            Value::List(items) => Some(items),
            _ => None,
        }
    }

    pub const fn as_expr(&self) -> Option<&X> {
        match self {
            Value::Expr(x) => Some(x),
            _ => None,
        }
    }
}

fn date_text(d: &Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

fn time_text(t: &Time) -> String {
    let mut s = format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);
    if t.nanosecond != 0 {
        s.push_str(format!(".{:09}", t.nanosecond).trim_end_matches('0'));
    }
    s
}

fn datetime_text(dt: &Datetime) -> String {
    let offset = match dt.offset {
        None => String::new(),
        Some(0) => "Z".to_string(),
        Some(m) => {
            format!(
                "{}{:02}:{:02}",
                if m < 0 { '-' } else { '+' },
                m.abs() / 60,
                m.abs() % 60
            )
        },
    };
    format!("{}T{}{offset}", date_text(&dt.date), time_text(&dt.time))
}
