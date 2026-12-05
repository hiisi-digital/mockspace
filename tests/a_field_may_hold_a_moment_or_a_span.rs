//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A field typed `date`, `time`, `datetime` or `span` holds a moment or a span: the reader
//! types each value, refuses one written another way as `wrong-type`, and the same text in
//! a `string` field passes.

mod common;

use std::fs;
use std::path::Path;
use std::process::Output;

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// A project with one namespace whose `when` is of type `ty`, and one row holding `value`
/// in it, as a string.
fn fixture(root: &Path, ty: &str, value: &str) {
    fixture_literal(root, ty, &format!("\"{value}\""));
}

/// As `fixture`, with the row's value written as `literal` in the TOML, quotes or none.
fn fixture_literal(root: &Path, ty: &str, literal: &str) {
    fs::create_dir_all(root.join(".git")).unwrap();
    let mock = root.join("mock");
    write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write(
        &mock.join("mockspace.toml"),
        &format!(
            r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "event"
title = "Events"
description = "Something that happened."

[[registry.namespace.field]]
name = "when"
type = "{ty}"
description = "When it happened, or for how long."
"#
        ),
    );
    write(
        &mock.join("registry/a.toml"),
        &format!("[[event]]\nid = \"first_one\"\nwhen = {literal}\n"),
    );
}

fn run(root: &Path) -> Output {
    common::mockspace()
        .current_dir(root.join("mock"))
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("the binary runs")
}

fn outcome(ty: &str, value: &str) -> (bool, String) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), ty, value);
    let out = run(tmp.path());
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Each type, the values written in its form, and values a person might write that are
/// not in it.
const CASES: &[(&str, &[&str], &[&str])] = &[
    ("date", &["2026-10-28", "2024-02-29"], &[
        "2026-13-01",
        "2026-10-32",
        "28.10.2026",
        "2026-10-28T10:00",
        "26-10-28",
    ]),
    ("time", &["18:49", "00:00", "18:49:05", "18:49:05.25"], &[
        "24:00", "6:30", "18:60", "18:49:61", "18h49",
    ]),
    (
        "datetime",
        &[
            "2026-10-27T18:49:00Z",
            "2026-10-27 18:49",
            "2026-10-27T18:49:00.123Z",
            "2026-10-27T18:49+02:00",
        ],
        &[
            "2026-10-27",
            "2026-10-27T18:49:00ZZ",
            "2026/10/27 18:49",
            "2026-10-27T25:00",
            "18:49",
        ],
    ),
    (
        "span",
        &["P3D", "PT1H30M", "P1W", "P1Y2M3DT4H5M6.5S", "PT0.5S", "P2M"],
        &["P", "PT", "P1DT", "1h", "P1H", "PT1D", "3 days"],
    ),
];

/// The control for the refusals below: every value written in its type's form passes, so
/// a refusal is about the form and not about the fixture.
#[test]
fn a_value_written_in_its_types_form_passes() {
    for (ty, good, _) in CASES {
        for v in *good {
            let (ok, err) = outcome(ty, v);
            assert!(ok, "`{v}` is a {ty}:\n{err}");
        }
    }
}

#[test]
fn a_value_written_another_way_is_refused() {
    for (ty, _, bad) in CASES {
        for v in *bad {
            let (ok, err) = outcome(ty, v);
            assert!(
                !ok && err.contains("wrong-type") && err.contains(v),
                "`{v}` is not a {ty} and must be refused by the reader, naming it:\n{err}"
            );
        }
    }
}

/// Without this, the refusals are consistent with a build refusing these texts in any field.
#[test]
fn the_same_text_in_a_string_field_passes() {
    for (_, _, bad) in CASES {
        for v in *bad {
            let (ok, err) = outcome("string", v);
            assert!(ok, "`{v}` is a string:\n{err}");
        }
    }
}

/// A date is a calendar date: a day the calendar lacks is refused although it is in the
/// form. The second value is the control: the same month with a day it has passes, so the
/// refusal is the calendar's and not the form's.
#[test]
fn a_day_the_calendar_lacks_is_refused() {
    let (ok, err) = outcome("date", "2026-02-30");
    assert!(
        !ok && err.contains("wrong-type"),
        "`2026-02-30` is no day of the calendar:\n{err}"
    );
    let (ok, err) = outcome("date", "2026-02-28");
    assert!(ok, "`2026-02-28` is a day of the calendar:\n{err}");
}

fn outcome_literal(ty: &str, literal: &str) -> (bool, String) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture_literal(tmp.path(), ty, literal);
    let out = run(tmp.path());
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A bare TOML date, time or datetime is the form's own moment, so a moment field holds it
/// as it holds the same moment written as text. A `span` has no TOML spelling of its own,
/// so a bare TOML value in a span field is the wrong type, and a valid span quoted is its
/// control.
#[test]
fn a_toml_date_or_time_is_a_moment() {
    let cases = [
        ("date", "2026-10-28"),
        ("time", "18:49:05"),
        ("datetime", "2026-10-27T18:49:00Z"),
    ];
    for (ty, text) in cases {
        let (ok, err) = outcome_literal(ty, text);
        assert!(ok, "bare `{text}` in a {ty} field is that moment:\n{err}");
        let (ok, err) = outcome_literal(ty, &format!("\"{text}\""));
        assert!(ok, "quoted `{text}` is a {ty}:\n{err}");
    }
    let (ok, err) = outcome_literal("span", "18:49:05");
    assert!(
        !ok && err.contains("wrong-type"),
        "bare `18:49:05` in a span field passed:\n{err}"
    );
    let (ok, err) = outcome_literal("span", "\"PT5M\"");
    assert!(ok, "quoted `PT5M` is a span:\n{err}");
}

/// The same bare date in a `string` field is the wrong type: the field holds text, and a
/// TOML date is not text.
#[test]
fn a_toml_date_in_a_string_field_is_the_wrong_type() {
    let (ok, err) = outcome_literal("string", "2026-10-28");
    assert!(!ok && err.contains("wrong-type"), "{err}");
    let (ok, err) = outcome_literal("string", "\"2026-10-28\"");
    assert!(ok, "the same date quoted is text:\n{err}");
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
