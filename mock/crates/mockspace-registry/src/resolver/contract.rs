//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The contract suite every resolver keeps, as one test, inside the crate or out of it.

use super::{Miss, PlainIds, Resolve, Resolver, Target};
use crate::typed::{Closed, Kinds, Layer, Origin, Refusal, Registry, Table, Value};

/// What makes a resolver over a closed registry, for the suite.
pub trait ResolverFixture {
    type Made<'r>: Resolve<'r>;
    /// The resolver of `registry`, the space it is of named `own`, plain ids read by `rule`, and
    /// `roots` the citation roots.
    fn make<'r>(
        &self,
        registry: &'r Registry<Closed>,
        own: Option<&str>,
        rule: PlainIds,
        roots: &[&str],
    ) -> Self::Made<'r>;
}

/// The fixture of [`Resolver`].
#[derive(Clone, Copy, Debug, Default)]
pub struct OneResolver;

impl ResolverFixture for OneResolver {
    type Made<'r> = Resolver<'r>;

    fn make<'r>(
        &self,
        registry: &'r Registry<Closed>,
        own: Option<&str>,
        rule: PlainIds,
        roots: &[&str],
    ) -> Resolver<'r> {
        Resolver::new(registry, own, rule, roots)
    }
}

/// The suite's world: one kind relating its rows through a field typed as the kind and a `ref`
/// list, with a text, a bounded integer and a closed set to answer into.
pub const WORLD: &str = r#"
[[registry.namespace]]
key = "note"

[[registry.namespace.field]]
name = "see"
type = "note[]"

[[registry.namespace.field]]
name = "rel"
type = "ref[]"

[[registry.namespace.field]]
name = "one"
type = "note"

[[registry.namespace.field]]
name = "cite"
type = "ref"

[[registry.namespace.field]]
name = "text"
type = "string"

[[registry.namespace.field]]
name = "label"
type = "string"

[[registry.namespace.field]]
name = "count"
type = "integer"
min = 0
max = 9

[[registry.namespace.field]]
name = "tier"
type = "string"
values = ["low", "high"]
"#;

/// The name of the space the registry is of, and of the one read into it, in the host's naming.
pub const HOME: &str = "home";
pub const FAR: &str = "far-side";

/// The kinds every law reads against.
pub fn kinds() -> Kinds {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "suite",
        text:  WORLD,
    }]);
    assert!(
        refused.is_empty(),
        "the suite's world declares cleanly: {refused:?}"
    );
    kinds
}

/// A closed registry of `files`, each read under its origin through the table carrier.
pub fn gathered(files: &[(&Origin, &str, &str)]) -> Registry<Closed> {
    let mut reg = Registry::new(kinds());
    for (origin, path, text) in files {
        reg.gather(origin, &Table, path, text.as_bytes());
    }
    reg.close()
}

/// The space read into the registry, by the name it is read under.
pub fn far() -> Origin {
    Origin::Named(FAR.to_string())
}

const HOME_ROWS: &str = r#"
[[note]]
id = "a"
see = ["b"]
rel = ["note::b", "far-side::note::x"]

[[note]]
id = "b"
text = "home b"

[[note]]
id = "c::d"
text = "deep"
"#;

const FAR_ROWS: &str = r#"
[[note]]
id = "a"
text = "far a"

[[note]]
id = "x"
see = ["a"]
rel = ["note::a", "far-side::note::a"]
"#;

/// The world as the space the registry is of reads it: its own rows and the far side's.
pub fn world() -> Registry<Closed> {
    gathered(&[(&Origin::Own, "home.toml", HOME_ROWS), (&far(), "far/rows.toml", FAR_ROWS)])
}

/// The laws a run applied.
#[derive(Debug, Default)]
pub struct Report {
    pub ran: Vec<&'static str>,
}

type Law<F> = fn(&F) -> Result<(), String>;

/// Every law, each with its name.
pub fn laws<F: ResolverFixture>() -> Vec<(&'static str, Law<F>)> {
    vec![
        ("1 an id is a path of the standard", id_is_a_path::<F>),
        ("2 an id answers one row", one_row::<F>),
        (
            "3 a plain id means the space the rule names",
            plain_rule::<F>,
        ),
        (
            "4 a reference into another space carries its name",
            prefix::<F>,
        ),
        (
            "5 nothing a space read by another writes reaches another",
            downward::<F>,
        ),
        (
            "6 a space is named once and never like a kind or a root",
            named_once::<F>,
        ),
        (
            "7 after a kind a key and at most one field",
            key_then_field::<F>,
        ),
        ("8 an id does not depend on the file", no_file::<F>),
        ("9 refsto lists exactly the rows citing a row", citing::<F>),
        ("10 an expression answers its field's type", answers::<F>),
    ]
}

/// Run every law over `f`; the first broken one is the error.
pub fn suite<F: ResolverFixture>(f: &F) -> Result<Report, String> {
    let mut report = Report::default();
    for (name, law) in laws::<F>() {
        law(f).map_err(|e| format!("law {name}: {e}"))?;
        report.ran.push(name);
    }
    Ok(report)
}

/// The id of what `text`, written in `from`, answers: `origin|kind::key` for a row, with
/// `::field` for a field, `space|origin` for a space; or the miss.
fn said<'r, R: Resolve<'r>>(r: &R, from: &Origin, text: &str) -> Result<String, Miss> {
    let at = |o: &Origin| {
        match o {
            Origin::Own => "own".to_string(),
            Origin::Named(n) => n.clone(),
        }
    };
    r.resolve(from, text).map(|t| {
        match t {
            Target::Space(o) => format!("space|{}", at(&o)),
            Target::Row(row) => format!("{}|{}", at(row.id().origin()), row.id().path()),
            Target::Field(row, f) => format!("{}|{}::{f}", at(row.id().origin()), row.id().path()),
            Target::Citing(all) => {
                let mut each: Vec<String> = all
                    .iter()
                    .map(|c| {
                        format!(
                            "{}|{}::{}",
                            at(c.row.id().origin()),
                            c.row.id().path(),
                            c.field
                        )
                    })
                    .collect();
                each.sort();
                each.join(", ")
            },
        }
    })
}

fn expect<'r, R: Resolve<'r>>(r: &R, from: &Origin, text: &str, want: &str) -> Result<(), String> {
    match said(r, from, text) {
        Ok(got) if got == want => Ok(()),
        got => {
            Err(format!(
                "`{text}` from {from:?} answered {got:?}, where `{want}` is owed"
            ))
        },
    }
}

fn expect_miss<'r, R: Resolve<'r>>(
    r: &R,
    from: &Origin,
    text: &str,
    is: fn(&Miss) -> bool,
    what: &str,
) -> Result<(), String> {
    match said(r, from, text) {
        Err(m) if is(&m) => Ok(()),
        got => {
            Err(format!(
                "`{text}` from {from:?} answered {got:?}, where {what} is owed"
            ))
        },
    }
}

pub fn id_is_a_path<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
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
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
    expect_miss(
        &r,
        &Origin::Own,
        "note::dup",
        |m| matches!(m, Miss::Withheld(_)),
        "withheld",
    )?;
    expect(&r, &Origin::Own, "note::a", "own|note::a")?;
    expect(&r, &far(), "note::dup", "far-side|note::dup")
}

pub fn plain_rule<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let written = f.make(&reg, Some(HOME), PlainIds::WhereWritten, &[]);
    expect(&written, &far(), "note::a", "far-side|note::a")?;
    expect(&written, &Origin::Own, "note::a", "own|note::a")?;
    let read = f.make(&reg, Some(HOME), PlainIds::WhereRead, &[]);
    expect(&read, &far(), "note::a", "own|note::a")?;
    expect(&read, &Origin::Own, "note::a", "own|note::a")
}

pub fn prefix<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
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

pub fn downward<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let third = Origin::Named("third".to_string());
    let reg = gathered(&[
        (&Origin::Own, "home.toml", HOME_ROWS),
        (&far(), "far/rows.toml", FAR_ROWS),
        (&third, "third.toml", "[[note]]\nid = \"q\"\n"),
    ]);
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
    let crosses = |m: &Miss| matches!(m, Miss::CrossesSpaces { .. });
    expect_miss(&r, &far(), "home::note::a", crosses, "crossing spaces")?;
    expect_miss(&r, &far(), "third::note::q", crosses, "crossing spaces")?;
    expect_miss(&r, &far(), "home", crosses, "crossing spaces")?;
    let alone = gathered(&[(&Origin::Own, "far/rows.toml", FAR_ROWS)]);
    let a = f.make(&alone, Some(FAR), PlainIds::default(), &[]);
    for text in ["note::a", "note::x", "far-side::note::a", "note::a::text"] {
        let read = said(&r, &far(), text).map(|s| s.replace("far-side|", "|"));
        let solo = said(&a, &Origin::Own, text).map(|s| s.replace("own|", "|"));
        if read != solo {
            return Err(format!(
                "`{text}` answers {read:?} read by another and {solo:?} alone"
            ));
        }
    }
    Ok(())
}

pub fn named_once<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let row = "[[note]]\nid = \"a\"\n";
    let named = |n: &str| Origin::Named(n.to_string());
    let reg = gathered(&[
        (&named("note"), "k.toml", row),
        (&named("mock"), "m.toml", row),
        (&named("twin"), "t1.toml", row),
        (&named("Twin"), "t2.toml", row),
    ]);
    let r = f.make(&reg, None, PlainIds::default(), &["mock"]);
    let kinds: Vec<&str> = r.refusals().iter().map(Refusal::kind).collect();
    for want in [
        "unnamed-space",
        "space-named-like-a-kind",
        "space-named-like-a-root",
        "space-named-twice",
    ] {
        if !kinds.contains(&want) {
            return Err(format!("no `{want}` among the refusals {kinds:?}"));
        }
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
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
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
        f.make(&one, Some(HOME), PlainIds::default(), &[]),
        f.make(&split, Some(HOME), PlainIds::default(), &[]),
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

pub fn citing<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let reg = world();
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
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
    let c = f.make(&changed, Some(HOME), PlainIds::default(), &[]);
    expect(&c, &Origin::Own, "refsto(note::b)", "")?;
    expect(&c, &Origin::Own, "refsto(note::c::d)", "own|note::a::rel")
}

pub fn answers<F: ResolverFixture>(f: &F) -> Result<(), String> {
    let rows = r#"
[[note]]
id = "b"
count = 5
label = "medium"

[[note]]
id = "ok"
cite = "{{ note::b }}"
one = "{{ note::b }}"
count = "{{ note::b::count }}"
see = ["{{ note::b }}"]

[[note]]
id = "wrong"
text = "{{ note::b }}"

[[note]]
id = "unset"
tier = "{{ note::b::label }}"

[[note]]
id = "loop"
text = "{{ note::loop::label }}"
label = "{{ note::loop::text }}"

[[note]]
id = "ghost"
cite = "{{ note::nobody }}"
"#;
    let reg = gathered(&[(&Origin::Own, "rows.toml", rows)]);
    let r = f.make(&reg, Some(HOME), PlainIds::default(), &[]);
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
    for (key, kind) in [
        ("wrong", "answer-of-wrong-type"),
        ("unset", "value-not-in-set"),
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
