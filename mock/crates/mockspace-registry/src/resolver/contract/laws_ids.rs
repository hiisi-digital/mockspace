//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The laws of an id and the spaces it is read in, one to eight.

use super::ResolverFixture;
use super::world::{
    FAR,
    FAR_ROWS,
    HOME,
    HOME_ROWS,
    expect,
    expect_miss,
    far,
    gathered,
    named,
    said,
    said_by,
    world,
};
use crate::resolver::{Miss, Resolve};
use crate::typed::{Closed, Origin, Refusal, Registry};

pub fn id_is_a_path<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), &[]);
    for text in ["note::B", "note::b-c", "note:::b", "note::{a,b}", "note::*"] {
        expect_miss(
            &r,
            &Origin::Own,
            text,
            |m| matches!(m, Miss::NotAnId(_)),
            "no id",
        )?;
    }
    expect(&r, &Origin::Own, "far-side::note::x", "far-side|note::x")?;
    expect(&r, &Origin::Own, "far_side::note::x", "far-side|note::x")
}

pub fn one_row<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let twice = "[[note]]\nid = \"dup\"\n";
    let reg = gathered(&[
        (&Origin::Own, "one.toml", twice),
        (&Origin::Own, "two.toml", twice),
        (&far(), "far.toml", twice),
        (&Origin::Own, "home.toml", HOME_ROWS),
        (&far(), "far/rows.toml", FAR_ROWS),
    ]);
    let r = f.make(&reg, Some(HOME), &[]);
    expect_miss(
        &r,
        &Origin::Own,
        "note::dup",
        |m| matches!(m, Miss::Withheld(_)),
        "withheld",
    )?;
    expect(&r, &Origin::Own, "note::a", "own|note::a")?;
    expect(
        &r,
        &Origin::Own,
        "far-side::note::dup",
        "far-side|note::dup",
    )
}

pub fn plain_rule<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), &[]);
    expect(&r, &Origin::Own, "note::a", "own|note::a")?;
    expect(&r, &far(), "note::a", "far-side|note::a")?;
    expect(&r, &far(), "note::a::text", "far-side|note::a::text")?;
    expect_miss(
        &r,
        &far(),
        "note::b",
        |m| matches!(m, Miss::NoRow(_)),
        "no row",
    )
}

pub fn prefix<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), &[]);
    expect(&r, &Origin::Own, "far-side::note::x", "far-side|note::x")?;
    expect_miss(
        &r,
        &Origin::Own,
        "note::x",
        |m| matches!(m, Miss::NoRow(_)),
        "no row",
    )?;
    expect(&r, &Origin::Own, "home", "space|own")?;
    expect(&r, &Origin::Own, "far_side", "space|far-side")?;
    expect(&r, &far(), "far_side", "space|far-side")?;
    expect(&r, &Origin::Own, "home::note::b", "own|note::b")
}

/// A text, whether a miss is the one it is held to, and that miss in words.
type Edge = (&'static str, fn(&Miss) -> bool, &'static str);

/// What law 5 reads beside the texts made from the rows, each with the miss it is held to from the
/// space read by another: a text the standard refuses, two names after a key, a first name that is
/// no space's, and a `refsto` of a `refsto`. None is put under a space's name, which would make
/// it another text.
const EDGES: [Edge; 4] = [
    ("note::B", |m| matches!(m, Miss::NotAnId(_)), "no id"),
    (
        "note::x::rel::more",
        |m| matches!(m, Miss::NoField { .. }),
        "no field",
    ),
    (
        "nowhere::note::x",
        |m| matches!(m, Miss::NothingNamed(_)),
        "nothing named",
    ),
    (
        "refsto(refsto(note::x))",
        |m| matches!(m, Miss::NotARow(_)),
        "not a row",
    ),
];

/// Every text law 5 reads, generated from the rows of `reg`: the bare name of each of `spaces`,
/// every row as a plain id, with every field its kind declares and with no row behind it, each
/// also under every space's name, the texts of [`EDGES`], and every one of them as the argument
/// of `refsto`.
fn texts_of(reg: &Registry<Closed>, spaces: &[&str]) -> Vec<String> {
    let mut plain = vec!["note::nobody".to_string()];
    for row in reg.rows() {
        let id = row.id().path().to_string();
        if let Some(kind) = row.kind() {
            plain.extend(kind.fields.iter().map(|d| format!("{id}::{}", d.name)));
        }
        plain.push(id);
    }
    plain.sort();
    plain.dedup();
    let mut texts: Vec<String> = spaces.iter().map(ToString::to_string).collect();
    for p in &plain {
        texts.push(p.clone());
        texts.extend(spaces.iter().map(|s| format!("{s}::{p}")));
    }
    texts.extend(EDGES.iter().map(|(text, ..)| (*text).to_string()));
    let citing: Vec<String> = texts.iter().map(|t| format!("refsto({t})")).collect();
    texts.extend(citing);
    texts
}

pub fn downward<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let third = Origin::Named("third".to_string());
    let reg = gathered(&[
        (&Origin::Own, "home.toml", HOME_ROWS),
        (&far(), "far/rows.toml", FAR_ROWS),
        (
            &third,
            "third.toml",
            "[[note]]\nid = \"q\"\ncite = \"note::q\"\n",
        ),
    ]);
    let r = f.make(&reg, Some(HOME), &[]);
    let alone = gathered(&[(&Origin::Own, "far/rows.toml", FAR_ROWS)]);
    let a = f.make(&alone, Some(FAR), &[]);
    let read_as = |o: &Origin| if *o == far() { "self".to_string() } else { named(o) };
    let alone_as = |o: &Origin| if *o == Origin::Own { "self".to_string() } else { named(o) };
    for (text, owed, what) in EDGES {
        match said_by(&r, &far(), text, &read_as) {
            Err(miss) if owed(&miss) => {},
            got => {
                return Err(format!(
                    "`{text}` from {:?} answered {got:?}, where {what} is owed",
                    far()
                ));
            },
        }
    }
    for text in texts_of(&reg, &[HOME, FAR, "far_side", "third"]) {
        let bare = text
            .strip_prefix("refsto(")
            .and_then(|t| t.strip_suffix(')'))
            .unwrap_or(&text);
        let first = bare.split("::").next().unwrap_or_default();
        let read = said_by(&r, &far(), &text, &read_as);
        if [HOME, "third"].contains(&first) {
            match read {
                Err(Miss::CrossesSpaces {
                    ..
                }) => continue,
                got => {
                    return Err(format!(
                        "`{text}` from {:?} answered {got:?}, where crossing spaces is owed",
                        far()
                    ));
                },
            }
        }
        let read = read.map_err(|m| m.to_string());
        let solo = said_by(&a, &Origin::Own, &text, &alone_as).map_err(|m| m.to_string());
        if read != solo {
            return Err(format!(
                "`{text}` answers {read:?} read by another and {solo:?} alone"
            ));
        }
    }
    Ok(())
}

/// A refusal of a space, as its kind and the space it names; `None` for any other refusal.
fn of_space(refusal: &Refusal) -> Option<String> {
    Some(match refusal {
        Refusal::UnnamedSpace {
            origin,
        } => format!("unnamed-space {}", named(origin)),
        Refusal::SpaceNamedLikeAKind {
            space,
        } => format!("space-named-like-a-kind {space}"),
        Refusal::SpaceNamedLikeARoot {
            space,
        } => format!("space-named-like-a-root {space}"),
        Refusal::SpaceNamedTwice {
            space,
            origins,
        } => {
            let each: Vec<String> = origins.iter().map(named).collect();
            format!("space-named-twice {space}: {}", each.join(", "))
        },
        _ => return None,
    })
}

pub fn named_once<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let row = "[[note]]\nid = \"a\"\n";
    let space = |n: &str| Origin::Named(n.to_string());
    let reg = gathered(&[
        (&space("note"), "k.toml", row),
        (&space("mock"), "m.toml", row),
        (&space("twin"), "t1.toml", row),
        (&space("Twin"), "t2.toml", row),
    ]);
    let r = f.make(&reg, None, &["mock"]);
    let mut got: Vec<String> = r.refusals().iter().filter_map(of_space).collect();
    got.sort();
    let want = [
        "space-named-like-a-kind note",
        "space-named-like-a-root mock",
        "space-named-twice twin: Twin, twin",
        "unnamed-space own",
    ];
    if got != want {
        return Err(format!(
            "{got:?} stand among the refusals, where {want:?} is owed"
        ));
    }
    expect_miss(
        &r,
        &Origin::Own,
        "twin::note::a",
        |m| matches!(m, Miss::NothingNamed(_)),
        "nothing named",
    )
}

pub fn key_then_field<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), &[]);
    expect(&r, &Origin::Own, "note::c::d", "own|note::c::d")?;
    expect(&r, &Origin::Own, "note::c::d::text", "own|note::c::d::text")?;
    let no_field = |m: &Miss| matches!(m, Miss::NoField { .. });
    expect_miss(
        &r,
        &Origin::Own,
        "note::c::d::text::more",
        no_field,
        "no field",
    )?;
    expect_miss(&r, &Origin::Own, "note::c::d::nope", no_field, "no field")?;
    expect_miss(
        &r,
        &Origin::Own,
        "note::c",
        |m| matches!(m, Miss::NoRow(_)),
        "no row",
    )
}

pub fn no_file<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let one = world();
    let split = gathered(&[
        (
            &Origin::Own,
            "deep/down/c.toml",
            "[[note]]\nid = \"c::d\"\ntext = \"deep\"\n",
        ),
        (
            &Origin::Own,
            "b.toml",
            "[[note]]\nid = \"b\"\ntext = \"home b\"\n",
        ),
        (
            &Origin::Own,
            "x/a.toml",
            "[[note]]\nid = \"a\"\nsee = [\"b\"]\nrel = [\"note::b\", \"far-side::note::x\"]\n",
        ),
        (&far(), "elsewhere/far.toml", FAR_ROWS),
    ]);
    let (r1, r2) = (
        f.make(&one, Some(HOME), &[]),
        f.make(&split, Some(HOME), &[]),
    );
    for text in [
        "note::a",
        "note::b",
        "note::c::d",
        "far-side::note::a",
        "far-side::note::x",
        "refsto(note::b)",
    ] {
        let (a, b) = (said(&r1, &Origin::Own, text), said(&r2, &Origin::Own, text));
        if a != b || a.is_err() {
            return Err(format!(
                "`{text}` answers {a:?} in one layout and {b:?} in another"
            ));
        }
    }
    Ok(())
}
