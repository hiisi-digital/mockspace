//! The fixed vocabulary of what a field holds, and the one place a raw value becomes one.

use core::fmt;

/// What a field may be declared to hold, before `[]`. The engine's own fixed set: a kind of
/// content is never a member, it is a declared kind, and a field holding one is `Row`.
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

/// A declared type: a scalar, or a list of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    pub scalar: Scalar,
    pub list:   bool,
}

/// The names of the fixed scalars, as a declaration spells them. One list, read by
/// [`Type::parse`] and by every test that runs over every type.
pub const SCALARS: &[&str] =
    &["string", "integer", "boolean", "date", "time", "datetime", "span", "ref"];

impl Type {
    /// The type `spelled` names, where `is_kind` says which names are declared kinds.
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
            k if is_kind(k) => Scalar::Row(k.to_string()),
            _ => return None,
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

/// A calendar date, held only once it is one: `2026-02-31` does not build.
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

/// A length of time, as ISO 8601 writes it, held by its parts. The text is kept so the
/// projection gives back what was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    text: String,
}

impl Span {
    /// `P3D`, `PT1H30M`, `P1W`: at least one part, each unit once and in order, `T` only
    /// before a part of the day.
    pub fn parse(text: &str) -> Option<Span> {
        let rest = text.strip_prefix('P')?;
        let (date, time) = match rest.split_once('T') {
            Some((d, t)) if !t.is_empty() => (d, Some(t)),
            Some(_) => return None,
            None => (rest, None),
        };
        let parts = |s: &str, units: &[char]| -> Option<usize> {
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
        };
        let d = parts(date, &['Y', 'M', 'W', 'D'])?;
        let t = match time {
            Some(t) => parts(t, &['H', 'M', 'S'])?,
            None => 0,
        };
        (d + t > 0).then(|| {
            Span {
                text: text.to_string(),
            }
        })
    }
}

/// An expression of the standard, written whole as one `{{ }}`, held unresolved. It is
/// built only once its inner text parses as a letkajenkka query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    text: String,
}

impl Expr {
    /// The expression `written` is, where the whole value is one `{{ }}` whose inside the
    /// standard reads: `None` where it is no expression, `Some(Err)` where it is one that
    /// does not parse.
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

    pub fn text(&self) -> &str {
        &self.text
    }
}

/// A value that cannot be made: the resolved state holds no expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Never {}

/// A row as read: a field may hold an expression the resolver has not answered.
pub type Unresolved = Expr;

/// A row as resolved: no field holds an expression, and the type says so.
#[cfg(not(feature = "resolved_holds_expr"))]
pub type Resolved = Never;
#[cfg(feature = "resolved_holds_expr")]
pub type Resolved = Expr;

/// What a field holds. `X` is what stands in for a value not yet resolved: [`Unresolved`]
/// for a row as read, [`Resolved`] for one the resolver answered, where it cannot be built.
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

impl<X: Spell> Value<X> {
    /// The one text projection every renderer and lint view reads: today's strings, a list
    /// joined with `, ` as the loader joins it now.
    pub fn text(&self) -> String {
        match self {
            Value::String(s) | Value::Ref(s) | Value::Row(s) => s.clone(),
            Value::Integer(n) => n.to_string(),
            Value::Boolean(b) => b.to_string(),
            Value::Date(d) => format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
            Value::Time(t) => time_text(t),
            Value::Datetime(dt) => {
                let off = match dt.offset {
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
                format!(
                    "{}T{}{off}",
                    Value::<X>::Date(dt.date).text(),
                    time_text(&dt.time)
                )
            },
            Value::Span(s) => s.text.clone(),
            Value::List(items) => items.iter().map(Value::text).collect::<Vec<_>>().join(", "),
            Value::Expr(x) => x.spell(),
        }
    }
}

fn time_text(t: &Time) -> String {
    let mut s = format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);
    if t.nanosecond != 0 {
        s.push_str(format!(".{:09}", t.nanosecond).trim_end_matches('0'));
    }
    s
}

/// How what stands for a value is written in text: an expression as its `{{ }}`.
pub trait Spell {
    fn spell(&self) -> String;
}

impl Spell for Expr {
    fn spell(&self) -> String {
        format!("{{{{ {} }}}}", self.text)
    }
}

impl Spell for Never {
    fn spell(&self) -> String {
        match *self {}
    }
}

/// Typed reads of a value, so a reader of a field of a known type does not match the enum.
impl<X> Value<X> {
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
