//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The contract suite every carrier instantiates, as one test, inside the crate or out of it.

use super::carrier::{Capacity, Carrier};
use super::decl::Layer;
use super::kinds::Kinds;
use super::raw::{Moment, Raw, toml_of};
use super::refusal::Refusal;
use super::registry::{Closed, Registry};
use super::row::Origin;
use super::table::Table;
use super::value::{SCALARS, Value};

#[path = "contract_partition.rs"]
mod partition;
pub use partition::{partitions, split};

/// A carrier that can also write rows in its form, for the suite.
pub trait CarrierFixture: Carrier {
    /// One file of the form holding `rows`, in the order given.
    fn write(&self, rows: &[Spec]) -> Vec<u8>;
    /// Bytes the form cannot read.
    fn unreadable(&self) -> Vec<u8>;
}

/// A row to write: its kind and key as the form spells them, and its fields as written.
#[derive(Clone, Debug)]
pub struct Spec {
    pub kind:   String,
    pub key:    Option<String>,
    pub fields: Vec<(String, Raw)>,
}

/// The suite's world: the shipped kinds, a kind with one field of every type and its list,
/// a required field, a bounded integer and a closed set.
pub const WORLD: &str = r#"
[[registry.namespace]]
key = "other"

[[registry.namespace]]
key = "every"

[[registry.namespace.field]]
name = "need"
type = "string"
required = true

[[registry.namespace.field]]
name = "small"
type = "integer"
min = 0
max = 9

[[registry.namespace.field]]
name = "tier"
type = "string"
values = ["low", "high"]
"#;

/// Every scalar of the fixed set and one declared kind, each with a raw value of its type
/// and one of another.
pub fn matrix() -> Vec<(&'static str, Raw, Raw)> {
    let moment = |date, time, offset| {
        Raw::Moment(Moment {
            date,
            time,
            offset,
        })
    };
    let all = vec![
        (
            "string",
            Raw::Str("a {{ templated }} text".into()),
            Raw::Int(3),
        ),
        ("integer", Raw::Int(7), Raw::Str("7".into())),
        ("boolean", Raw::Bool(true), Raw::Str("true".into())),
        (
            "date",
            moment(Some((2026, 2, 28)), None, None),
            Raw::Str("2026-02-31".into()),
        ),
        ("time", Raw::Str("18:49:00".into()), Raw::Int(1849)),
        (
            "datetime",
            moment(Some((2026, 10, 27)), Some((18, 49, 0, 0)), Some(0)),
            Raw::Bool(false),
        ),
        ("span", Raw::Str("PT1H30M".into()), Raw::Str("P".into())),
        (
            "ref",
            Raw::Str("reference::a_paper".into()),
            Raw::Str("  ".into()),
        ),
        (
            "other",
            Raw::Str("one::two".into()),
            Raw::Str("Not A Key".into()),
        ),
    ];
    assert_eq!(
        all.len(),
        SCALARS.len() + 1,
        "the matrix names every scalar and one kind"
    );
    all
}

fn world() -> String {
    let mut w = WORLD.to_string();
    for (ty, ..) in matrix() {
        for (suffix, list) in [("", ""), ("_list", "[]")] {
            w.push_str(&format!(
                "\n[[registry.namespace.field]]\nname = \"f_{ty}{suffix}\"\ntype = \"{ty}{list}\"\n"
            ));
        }
    }
    w
}

/// The kinds the suite reads every carrier against.
pub fn kinds() -> Kinds {
    let w = world();
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "suite",
        text:  &w,
    }]);
    assert!(
        refused.is_empty(),
        "the suite's world declares cleanly: {refused:?}"
    );
    kinds
}

/// A row of `every` with every field of every type written well.
pub fn full() -> Spec {
    let mut fields = vec![
        ("need".to_string(), Raw::Str("x".into())),
        ("small".to_string(), Raw::Int(4)),
        ("tier".to_string(), Raw::Str("low".into())),
    ];
    for (ty, good, _) in matrix() {
        fields.push((format!("f_{ty}"), good.clone()));
        fields.push((format!("f_{ty}_list"), Raw::Array(vec![good.clone(), good])));
    }
    Spec {
        kind: "every".into(),
        key: Some("a::b".into()),
        fields,
    }
}

pub(crate) fn spec(kind: &str, key: &str, fields: &[(&str, Raw)]) -> Spec {
    Spec {
        kind:   kind.into(),
        key:    Some(key.into()),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    }
}

pub(crate) fn read<C: CarrierFixture>(c: &C, files: &[(&str, Vec<u8>)]) -> Registry<Closed> {
    let mut reg = Registry::new(kinds());
    for (path, bytes) in files {
        reg.gather(&Origin::Own, c, path, bytes);
    }
    reg.close()
}

/// The laws a suite run applied and the ones the carrier's capacity makes inapplicable.
#[derive(Debug, Default)]
pub struct Report {
    pub ran:            Vec<&'static str>,
    pub not_applicable: Vec<&'static str>,
}

type Law<C> = fn(&C) -> Result<(), String>;

/// Every law, each with its name.
pub fn laws<C: CarrierFixture>() -> Vec<(&'static str, Law<C>)> {
    vec![
        ("1 round trip", round_trip::<C>),
        ("2 the file is no part of a row", file_is_no_part::<C>),
        ("3 a second row of one id is handed back", second_row::<C>),
        ("4 refusals by name", refusals_by_name::<C>),
        (
            "5 an unreadable file gives one refusal and no row",
            unreadable::<C>,
        ),
        ("6 order does not matter", order::<C>),
        ("7 the same bytes give the same rows", same_bytes::<C>),
        (
            "8 the rows do not depend on how they are split into files",
            split::<C>,
        ),
    ]
}

/// Run every law over `c`; the first broken one is the error.
pub fn suite<C: CarrierFixture>(c: &C) -> Result<Report, String> {
    let mut report = Report::default();
    for (name, law) in laws::<C>() {
        if name.starts_with('3') && c.capacity() == Capacity::One {
            report.not_applicable.push(name);
            continue;
        }
        law(c).map_err(|e| format!("law {name}: {e}"))?;
        report.ran.push(name);
    }
    Ok(report)
}

pub fn round_trip<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let vocab = spec("vocab", "mode", &[
        ("kind", Raw::Str("phase".into())),
        ("name", Raw::Str("Mode".into())),
        ("what", Raw::Str("one".into())),
    ]);
    for (i, s) in [full(), vocab].into_iter().enumerate() {
        let path = format!("dir/f{i}.x");
        let reg = read(c, &[(&path, c.write(std::slice::from_ref(&s)))]);
        if !reg.refusals().is_empty() {
            return Err(format!(
                "a well written row was refused: {:?}",
                reg.refusals()
            ));
        }
        let key = s.key.clone().unwrap_or_default();
        let row = reg
            .row(&s.kind, &key)
            .ok_or_else(|| format!("`{}::{key}` was not read", s.kind))?;
        if row.place().file() != path {
            return Err(format!(
                "the place of `{key}` is {:?}, not `{path}`",
                row.place()
            ));
        }
        if row.fields().len() != s.fields.len() {
            return Err(format!(
                "{} of {} fields came back",
                row.fields().len(),
                s.fields.len()
            ));
        }
        for (name, _) in &s.fields {
            let v = row
                .field(name)
                .ok_or_else(|| format!("field `{name}` was lost"))?;
            if matches!(v, Value::String(_))
                && !name.starts_with("f_string")
                && !["need", "tier", "kind", "name", "what"].contains(&name.as_str())
            {
                return Err(format!("field `{name}` came back as text"));
            }
        }
    }
    Ok(())
}

pub fn file_is_no_part<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let s = full();
    let one = read(c, &[("a.x", c.write(std::slice::from_ref(&s)))]);
    let two = read(c, &[("deep/b.x", c.write(std::slice::from_ref(&s)))]);
    let (Some(a), Some(b)) = (one.row("every", "a::b"), two.row("every", "a::b")) else {
        return Err("the row is not read under its own key from both files".into());
    };
    if a.id() != b.id() || a.fields() != b.fields() {
        return Err("the same row in two files reads as two rows".into());
    }
    let both = read(c, &[
        ("a.x", c.write(std::slice::from_ref(&s))),
        ("deep/b.x", c.write(std::slice::from_ref(&s))),
    ]);
    match both.refusals() {
        [
            Refusal::DuplicateId {
                places,
                ..
            },
        ] if places.len() == 2 => Ok(()),
        other => {
            Err(format!(
                "one row in two files is not one id with both places: {other:?}"
            ))
        },
    }
}

pub fn second_row<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let s = full();
    let reg = read(c, &[("a.x", c.write(&[s.clone(), s]))]);
    match reg.refusals() {
        [
            Refusal::DuplicateId {
                places,
                ..
            },
        ] if places.len() == 2 => Ok(()),
        other => {
            Err(format!(
                "a second row of one id was not handed back: {other:?}"
            ))
        },
    }
}

/// One file a case, so a carrier of one row a file is held to every case.
pub fn refusals_by_name<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let mut cases: Vec<(Spec, &'static str, Vec<String>)> = Vec::new();
    for (ty, _, bad) in matrix() {
        for (field, value) in [
            (format!("f_{ty}"), bad.clone()),
            (format!("f_{ty}_list"), Raw::Array(vec![bad])),
        ] {
            let mut s = full();
            s.fields.retain(|(n, _)| *n != field);
            s.fields.push((field.clone(), value));
            cases.push((s, "wrong-type", vec!["every".into(), "a::b".into(), field]));
        }
    }
    let mut s = full();
    s.fields.push(("stray".into(), Raw::Int(1)));
    cases.push((s, "undeclared-field", vec!["every".into(), "stray".into()]));
    let mut s = full();
    s.fields.retain(|(n, _)| n != "need");
    cases.push((s, "missing-field", vec!["every".into(), "need".into()]));
    let mut s = full();
    s.fields.retain(|(n, _)| n != "small");
    s.fields.push(("small".into(), Raw::Int(10)));
    cases.push((s, "value-out-of-bounds", vec!["small".into(), "10".into()]));
    let mut s = full();
    s.fields.retain(|(n, _)| n != "tier");
    s.fields.push(("tier".into(), Raw::Str("mid".into())));
    cases.push((s, "value-not-in-set", vec!["tier".into(), "mid".into()]));
    let mut s = full();
    s.kind = "evry".into();
    cases.push((s, "undeclared-kind", vec!["evry".into(), "every".into()]));
    let mut s = full();
    s.key = None;
    cases.push((s, "missing-id", vec!["every".into()]));
    let mut s = full();
    s.key = Some("A-B".into());
    cases.push((s, "malformed-key", vec!["A-B".into()]));
    let mut s = full();
    s.fields.retain(|(n, _)| n != "f_integer");
    s.fields
        .push(("f_integer".into(), Raw::Str("{{ not a query ( }}".into())));
    cases.push((s, "malformed-expression", vec!["f_integer".into()]));
    for (s, kind, names) in cases {
        let reg = read(c, &[("case.x", c.write(std::slice::from_ref(&s)))]);
        if reg.rows().next().is_some() {
            return Err(format!("a row was kept beside its `{kind}` refusal"));
        }
        let Some(r) = reg.refusals().iter().find(|r| r.kind() == kind) else {
            return Err(format!("no `{kind}` refusal: {:?}", reg.refusals()));
        };
        let said = format!("{r:?}");
        if let Some(n) = names.iter().find(|n| !said.contains(n.as_str())) {
            return Err(format!("the `{kind}` refusal does not name `{n}`: {said}"));
        }
        if !said.contains("case.x") {
            return Err(format!(
                "the `{kind}` refusal does not name its file: {said}"
            ));
        }
    }
    Ok(())
}

pub fn unreadable<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let reg = read(c, &[("bad.x", c.unreadable())]);
    match (reg.rows().count(), reg.refusals()) {
        (
            0,
            [
                Refusal::Unreadable {
                    place,
                    ..
                },
            ],
        ) if place.file() == "bad.x" => Ok(()),
        (n, r) => Err(format!("an unreadable file gave {n} rows and {r:?}")),
    }
}

pub fn order<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let mut specs: Vec<Spec> = ["p", "q", "r"]
        .iter()
        .map(|k| {
            let mut s = full();
            s.key = Some((*k).into());
            s
        })
        .collect();
    let files = |specs: &[Spec]| -> Vec<(String, Vec<u8>)> {
        if c.capacity() == Capacity::One {
            specs
                .iter()
                .map(|s| {
                    (
                        format!("{}.x", s.key.clone().unwrap_or_default()),
                        c.write(std::slice::from_ref(s)),
                    )
                })
                .collect()
        } else {
            vec![("all.x".to_string(), c.write(specs))]
        }
    };
    let set = |files: Vec<(String, Vec<u8>)>| {
        let refs: Vec<(&str, Vec<u8>)> =
            files.iter().map(|(p, b)| (p.as_str(), b.clone())).collect();
        let reg = read(c, &refs);
        reg.rows()
            .map(|r| (r.id().clone(), r.fields().clone()))
            .collect::<Vec<_>>()
    };
    let forward = set(files(&specs));
    specs.reverse();
    let mut backward_files = files(&specs);
    let backward = set(backward_files.clone());
    backward_files.reverse();
    let shuffled = set(backward_files);
    if forward.len() != 3 || forward != backward || forward != shuffled {
        return Err(format!(
            "the rows read depend on the order written: {} {} {}",
            forward.len(),
            backward.len(),
            shuffled.len()
        ));
    }
    Ok(())
}

pub fn same_bytes<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let bytes = c.write(&[full()]);
    let (a, b) = (c.read("a.x", &bytes), c.read("a.x", &bytes));
    if a != b {
        return Err("two reads of the same bytes differ".into());
    }
    Ok(())
}

/// The table carrier writes its own files: one array of tables a kind, each row a table.
impl CarrierFixture for Table {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        let mut out = String::new();
        for s in rows {
            out.push_str(&format!("[[{}]]\n", s.kind));
            if let Some(key) = &s.key {
                out.push_str(&format!("id = {}\n", toml_of(&Raw::Str(key.clone()))));
            }
            for (name, value) in &s.fields {
                out.push_str(&format!("{name} = {}\n", toml_of(value)));
            }
            out.push('\n');
        }
        out.into_bytes()
    }

    fn unreadable(&self) -> Vec<u8> {
        b"[[every]\nid = \"a\"\n".to_vec()
    }
}
