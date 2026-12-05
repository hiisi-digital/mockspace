//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The laws of what a resolver answers beyond one target, nine and ten: the rows citing a row,
//! and a row's expressions answered into their fields.

use super::super::Resolve;
use super::ResolverFixture;
use super::world::{FAR_ROWS, HOME, HOME_ROWS, expect, far, gathered, world};
use crate::typed::{Closed, Origin, Registry, SCALARS, Value};

pub fn citing<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), &[]);
    expect(
        &r,
        &Origin::Own,
        "refsto(note::b)",
        "own|note::a::rel, own|note::a::see",
    )?;
    expect(
        &r,
        &Origin::Own,
        "refsto(far-side::note::x)",
        "own|note::a::rel",
    )?;
    expect(
        &r,
        &Origin::Own,
        "refsto(far-side::note::a)",
        "far-side|note::x::rel, far-side|note::x::see",
    )?;
    expect(&r, &far(), "refsto(note::x)", "")?;
    let changed = gathered(&[
        (
            &Origin::Own,
            "home.toml",
            &HOME_ROWS.replace(
                "see = [\"b\"]\nrel = [\"note::b\", \"far-side::note::x\"]",
                "rel = [\"note::c::d\"]",
            ),
        ),
        (&far(), "far/rows.toml", FAR_ROWS),
    ]);
    let c = f.make(&changed, Some(HOME), &[]);
    expect(&c, &Origin::Own, "refsto(note::b)", "")?;
    expect(&c, &Origin::Own, "refsto(note::c::d)", "own|note::a::rel")
}

/// For each scalar of the crate, the field of the world that holds it and a value of it as a
/// table file writes one.
const EVERY_SCALAR: &[(&str, &str, &str)] = &[
    ("string", "text", "\"some text\""),
    ("integer", "count", "5"),
    ("boolean", "on", "true"),
    ("date", "day", "2026-02-28"),
    ("time", "at", "\"18:49:00\""),
    ("datetime", "when", "2026-10-27T18:49:00Z"),
    ("span", "long", "\"PT1H30M\""),
    ("ref", "cite", "\"note::b\""),
];

/// Every scalar answered into a field of its type from the same field of another row: the answer
/// is the value the other row holds.
fn every_scalar<'r, R: Resolve<'r>>(r: &R, reg: &'r Registry<Closed>) -> Result<(), String> {
    for scalar in SCALARS {
        if !EVERY_SCALAR.iter().any(|(s, ..)| s == scalar) {
            return Err(format!("no field of the world answers into `{scalar}`"));
        }
    }
    let row = |key: &str| {
        reg.row("note", key)
            .ok_or_else(|| format!("`note::{key}` was not read"))
    };
    let held = r
        .answer(row("held")?)
        .map_err(|e| format!("`note::held` was refused: {e:?}"))?;
    let each = r
        .answer(row("each")?)
        .map_err(|e| format!("`note::each` was refused: {e:?}"))?;
    for (scalar, field, _) in EVERY_SCALAR {
        if each.get(*field).is_none() || each.get(*field) != held.get(*field) {
            return Err(format!(
                "`note::each::{field}`, a `{scalar}`, answered {:?}, where {:?} is owed",
                each.get(*field),
                held.get(*field)
            ));
        }
    }
    Ok(())
}

pub fn answers<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let held: String = EVERY_SCALAR
        .iter()
        .map(|(_, field, value)| format!("{field} = {value}\n"))
        .collect();
    let each: String = EVERY_SCALAR
        .iter()
        .map(|(_, field, _)| format!("{field} = \"{{{{ note::held::{field} }}}}\"\n"))
        .collect();
    let rows = format!(
        r#"
[[note]]
id = "b"
count = 5
label = "medium"

[[note]]
id = "held"
{held}
[[note]]
id = "each"
{each}
[[note]]
id = "ok"
cite = "{{{{ note::b }}}}"
one = "{{{{ note::b }}}}"
count = "{{{{ note::b::count }}}}"
see = ["{{{{ note::b }}}}"]

[[note]]
id = "wrong"
text = "{{{{ note::b }}}}"

[[note]]
id = "unset"
tier = "{{{{ note::b::label }}}}"

[[note]]
id = "tight"
small = "{{{{ note::b::count }}}}"

[[note]]
id = "loop"
text = "{{{{ note::loop::label }}}}"
label = "{{{{ note::loop::text }}}}"

[[note]]
id = "ghost"
cite = "{{{{ note::nobody }}}}"
"#
    );
    let reg = gathered(&[(&Origin::Own, "rows.toml", &rows)]);
    let r = f.make(&reg, Some(HOME), &[]);
    let row = |key: &str| {
        reg.row("note", key)
            .ok_or_else(|| format!("`note::{key}` was not read"))
    };
    let ok = r
        .answer(row("ok")?)
        .map_err(|e| format!("`note::ok` was refused: {e:?}"))?;
    let want = [
        ("cite", Value::Ref("note::b".into())),
        ("one", Value::Row("b".into())),
        ("count", Value::Integer(5)),
        ("see", Value::List(vec![Value::Row("b".into())])),
    ];
    for (name, v) in want {
        if ok.get(name) != Some(&v) {
            return Err(format!(
                "`note::ok::{name}` answered {:?}, where {v:?} is owed",
                ok.get(name)
            ));
        }
    }
    every_scalar(&r, &reg)?;
    for (key, kind) in [
        ("wrong", "answer-of-wrong-type"),
        ("unset", "value-not-in-set"),
        ("tight", "value-out-of-bounds"),
        ("loop", "expression-cycle"),
        ("ghost", "unresolved-expression"),
    ] {
        match r.answer(row(key)?) {
            Err(why) if why.iter().any(|w| w.kind() == kind) => {},
            got => {
                return Err(format!(
                    "`note::{key}` answered {got:?}, where `{kind}` is owed"
                ));
            },
        }
    }
    Ok(())
}
