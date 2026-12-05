//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The typing of one raw value, over every type of the fixed set and a declared kind.

use super::super::raw::{Moment, Raw, raw_of, with_toml};
use super::super::value::{Date, Datetime, Expr, SCALARS, Span, Time, Type, Unresolved, Value};
use super::Misfit;

fn moment(
    date: Option<(u16, u8, u8)>,
    time: Option<(u8, u8, u8, u32)>,
    offset: Option<i16>,
) -> Raw {
    Raw::Moment(Moment {
        date,
        time,
        offset,
    })
}

/// Every scalar of the fixed set and one declared kind: its spelling, a raw value of it, the
/// value that raw value types to, and a raw value of another type. Read from [`SCALARS`], so a
/// scalar added there and not here fails the first test.
fn matrix() -> Vec<(&'static str, Raw, Value<Unresolved>, Raw)> {
    let all = vec![
        (
            "string",
            Raw::Str("a {{ templated }} text".into()),
            Value::String("a {{ templated }} text".into()),
            Raw::Int(3),
        ),
        (
            "integer",
            Raw::Int(7),
            Value::Integer(7),
            Raw::Str("7".into()),
        ),
        (
            "boolean",
            Raw::Bool(true),
            Value::Boolean(true),
            Raw::Str("true".into()),
        ),
        (
            "date",
            moment(Some((2026, 2, 28)), None, None),
            Value::Date(Date::new(2026, 2, 28).unwrap()),
            Raw::Str("2026-02-31".into()),
        ),
        (
            "time",
            Raw::Str("18:49:00".into()),
            Value::Time(Time::new(18, 49, 0, 0).unwrap()),
            Raw::Int(1849),
        ),
        (
            "datetime",
            moment(Some((2026, 10, 27)), Some((18, 49, 0, 0)), Some(0)),
            Value::Datetime(Datetime::new(
                Date::new(2026, 10, 27).unwrap(),
                Time::new(18, 49, 0, 0).unwrap(),
                Some(0),
            )),
            Raw::Bool(false),
        ),
        (
            "span",
            Raw::Str("PT1H30M".into()),
            Value::Span(Span::parse("PT1H30M").unwrap()),
            Raw::Str("P".into()),
        ),
        (
            "ref",
            Raw::Str("reference::a_paper".into()),
            Value::Ref("reference::a_paper".into()),
            Raw::Str("  ".into()),
        ),
        (
            "other",
            Raw::Str("one::two".into()),
            Value::Row("one::two".into()),
            Raw::Str("Not A Key".into()),
        ),
    ];
    for s in SCALARS {
        assert!(
            all.iter().any(|(t, ..)| t == s),
            "the matrix leaves out `{s}`"
        );
    }
    assert_eq!(
        all.len(),
        SCALARS.len() + 1,
        "the matrix names every scalar and one kind"
    );
    all
}

fn ty(spelled: &str) -> Type {
    Type::parse(spelled, |k| k == "other").unwrap_or_else(|| panic!("`{spelled}` is no type"))
}

#[test]
fn every_type_types_its_value_and_refuses_its_misfit_scalar_and_list() {
    for (name, good, typed, bad) in matrix() {
        assert_eq!(
            ty(name).typed(&good),
            Ok(typed.clone()),
            "`{name}` of {good:?}"
        );
        assert_eq!(
            ty(name).typed(&bad),
            Err(Misfit::Type),
            "`{name}` took {bad:?}"
        );
        let list = format!("{name}[]");
        assert_eq!(
            ty(&list).typed(&Raw::Array(vec![good.clone(), good.clone()])),
            Ok(Value::List(vec![typed.clone(), typed])),
            "`{list}`"
        );
        assert_eq!(
            ty(&list).typed(&Raw::Array(vec![good.clone(), bad])),
            Err(Misfit::Type),
            "`{list}` took a misfit member"
        );
        assert_eq!(
            ty(&list).typed(&good),
            Err(Misfit::Type),
            "`{list}` took a bare member"
        );
    }
}

#[test]
fn a_float_is_no_value_of_any_type() {
    for (name, ..) in matrix() {
        assert_eq!(
            ty(name).typed(&Raw::Float(1.5)),
            Err(Misfit::Type),
            "`{name}` took a float"
        );
    }
}

#[test]
fn a_date_is_a_date_of_the_calendar_bare_or_as_text() {
    let date = ty("date");
    assert_eq!(
        date.typed(&Raw::Str("2026-02-31".into())),
        Err(Misfit::Type)
    );
    assert_eq!(
        date.typed(&moment(Some((2026, 2, 31)), None, None)),
        Err(Misfit::Type)
    );
    assert_eq!(
        date.typed(&Raw::Str("2023-02-29".into())),
        Err(Misfit::Type)
    );
    let leap = Value::Date(Date::new(2024, 2, 29).unwrap());
    assert_eq!(date.typed(&Raw::Str("2024-02-29".into())), Ok(leap.clone()));
    assert_eq!(
        date.typed(&moment(Some((2024, 2, 29)), None, None)),
        Ok(leap)
    );
    assert_eq!(
        ty("datetime")
            .typed(&Raw::Str("2026-10-27 18:49:00+02:00".into()))
            .map(|v| v.text()),
        Ok("2026-10-27T18:49:00+02:00".into())
    );
    assert_eq!(
        date.typed(&Raw::Str("2026-10-27T18:49:00".into())),
        Err(Misfit::Type),
        "a datetime is no date"
    );
}

#[test]
fn a_whole_value_in_braces_is_an_expression_in_every_field_and_braces_in_text_are_text() {
    let expr = Expr::of("{{ reg::vocab::xpbd }}").unwrap().unwrap();
    for (name, ..) in matrix() {
        let whole = Raw::Str("{{ reg::vocab::xpbd }}".into());
        assert_eq!(
            ty(name).typed(&whole),
            Ok(Value::Expr(expr.clone())),
            "`{name}`"
        );
        let list = format!("{name}[]");
        assert_eq!(
            ty(&list).typed(&whole),
            Ok(Value::Expr(expr.clone())),
            "one expression for the whole `{list}`"
        );
        assert_eq!(
            ty(&list).typed(&Raw::Array(vec![whole.clone()])),
            Ok(Value::List(vec![Value::Expr(expr.clone())])),
            "an expression as a member of `{list}`"
        );
        let malformed = ty(name).typed(&Raw::Str("{{ not a query ( }}".into()));
        assert!(
            matches!(malformed, Err(Misfit::Expression(_))),
            "`{name}`: {malformed:?}"
        );
    }
    assert_eq!(
        ty("string").typed(&Raw::Str("see {{ reg::vocab::xpbd }} here".into())),
        Ok(Value::String("see {{ reg::vocab::xpbd }} here".into()))
    );
    assert_eq!(
        ty("integer").typed(&Raw::Str("see {{ reg::vocab::xpbd }} here".into())),
        Err(Misfit::Type)
    );
}

#[test]
fn the_projection_of_every_variant_is_todays_text() {
    let e = Expr::of("{{ reg::vocab::xpbd }}").unwrap().unwrap();
    let cases: Vec<(Value<Unresolved>, &str)> = vec![
        (Value::String("a b".into()), "a b"),
        (Value::Integer(-4), "-4"),
        (Value::Boolean(false), "false"),
        (Value::Date(Date::new(2026, 1, 2).unwrap()), "2026-01-02"),
        (
            Value::Time(Time::new(8, 5, 0, 500_000_000).unwrap()),
            "08:05:00.5",
        ),
        (
            Value::Datetime(Datetime::new(
                Date::new(2026, 1, 2).unwrap(),
                Time::new(8, 5, 0, 0).unwrap(),
                Some(-90),
            )),
            "2026-01-02T08:05:00-01:30",
        ),
        (
            Value::Datetime(Datetime::new(
                Date::new(2026, 1, 2).unwrap(),
                Time::new(8, 5, 0, 0).unwrap(),
                None,
            )),
            "2026-01-02T08:05:00",
        ),
        (Value::Span(Span::parse("P1W").unwrap()), "P1W"),
        (Value::Ref("mock::design::a".into()), "mock::design::a"),
        (Value::Row("a::b".into()), "a::b"),
        (
            Value::List(vec![Value::Integer(1), Value::Integer(2)]),
            "1, 2",
        ),
        (Value::Expr(e), "{{ reg::vocab::xpbd }}"),
    ];
    for (v, text) in cases {
        assert_eq!(v.text(), text, "{v:?}");
    }
}

#[test]
fn the_toml_spelling_of_every_value_reads_back_as_the_same_value() {
    let e = Expr::of("{{ reg::vocab::xpbd }}").unwrap().unwrap();
    let mut cases: Vec<(String, Value<Unresolved>)> = matrix()
        .into_iter()
        .map(|(n, _, v, _)| (n.to_string(), v))
        .collect();
    cases.push((
        "string".into(),
        Value::String("quote \" and \\ and\nline".into()),
    ));
    cases.push(("integer".into(), Value::Expr(e)));
    cases.push((
        "integer[]".into(),
        Value::List(vec![Value::Integer(1), Value::Integer(2)]),
    ));
    for (name, v) in cases {
        let doc = format!("v = {}\n", v.toml());
        let raw = with_toml(doc.as_bytes(), |root| root.children().next().map(raw_of))
            .unwrap()
            .unwrap();
        assert_eq!(
            ty(&name).typed(&raw),
            Ok(v.clone()),
            "`{name}` written as {doc}"
        );
    }
}

#[test]
fn a_span_is_held_only_when_valid() {
    for good in ["P3D", "PT1H30M", "P1W", "P1Y2M3DT4H5M6.5S"] {
        assert!(Span::parse(good).is_some(), "{good}");
    }
    for bad in ["P", "PT", "3D", "P1D2Y", "P1.5D", "PD", "P1DT"] {
        assert!(Span::parse(bad).is_none(), "{bad}");
    }
}
