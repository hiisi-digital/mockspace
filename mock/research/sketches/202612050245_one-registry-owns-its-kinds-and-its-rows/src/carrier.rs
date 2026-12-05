//! The raw form every carrier hands back, the trait, and two carriers that read bytes.

use core::fmt;

use tomlfuse_parse::{Entry, Holds, Node, Options, Scalar, Version, nodes_for, parse};

/// Where a row was read: the file, from the space's root, and the line. Carried with the row
/// and never compared. A carrier outside the crate builds it, so it has a public constructor:
/// forging one moves where a reader looks, never what a row is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    file: String,
    line: u32,
}

impl Place {
    pub fn new(file: &str, line: u32) -> Place {
        Place {
            file: file.to_string(),
            line,
        }
    }

    pub fn file(&self) -> &str {
        &self.file
    }

    pub fn line(&self) -> u32 {
        self.line
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// A moment as a form wrote it, before anyone says which of the three time types it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub date:   Option<(u16, u8, u8)>,
    pub time:   Option<(u8, u8, u8, u32)>,
    pub offset: Option<i16>,
}

/// A value as the form wrote it, tagged by the form's own types and by nothing a kind says.
/// Every carrier hands back this, and the registry alone turns it into a [`crate::Value`].
#[derive(Clone, Debug, PartialEq)]
pub enum Raw {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Moment(Moment),
    Array(Vec<Raw>),
    Table(Vec<(String, Raw)>),
}

/// One row as a carrier read it: the kind and the key as the form spells them, never as a
/// field, and every field written, a second of one name included.
#[derive(Clone, Debug, PartialEq)]
pub struct RawRow {
    pub kind:   String,
    pub id:     Option<Raw>,
    pub fields: Vec<(String, Raw)>,
    pub place:  Place,
}

/// What one read gave: the rows, and the refusals of what could not be read as the form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carried {
    pub rows:     Vec<RawRow>,
    pub refusals: Vec<crate::Refusal>,
}

/// How many rows a file of the form can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capacity {
    One,
    Many,
}

/// The one trait every carrier of rows implements. It is handed the path of the file in the
/// space and its bytes, and nothing else: no kinds table, no store, no config. It reads the
/// bytes as its form and hands back raw rows; what a kind says of a value is the registry's.
pub trait Carrier {
    /// What the form is called in a refusal.
    fn form(&self) -> &'static str;
    fn capacity(&self) -> Capacity;
    fn read(&self, path: &str, bytes: &[u8]) -> Carried;
}

/// The line `offset` falls on in `bytes`.
pub fn line_of(bytes: &[u8], offset: usize) -> u32 {
    1 + bytes[.. offset.min(bytes.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count() as u32
}

fn text_of(s: tomlfuse_parse::Str<'_>) -> String {
    s.chars().collect()
}

fn raw_of(e: Entry<'_, '_>) -> Raw {
    match e.holds() {
        Holds::Scalar => {
            match e.scalar() {
                Some(Scalar::String(s)) => Raw::Str(text_of(s)),
                Some(Scalar::Integer(n)) => Raw::Int(n),
                Some(Scalar::Float(x)) => Raw::Float(x),
                Some(Scalar::Boolean(b)) => Raw::Bool(b),
                Some(Scalar::Datetime(d)) => {
                    Raw::Moment(Moment {
                        date:   d.date.map(|d| (d.year, d.month, d.day)),
                        time:   d.time.map(|t| (t.hour, t.minute, t.second, t.nanosecond)),
                        offset: d.offset.map(|o| {
                            match o {
                                tomlfuse_parse::Offset::Utc => 0,
                                tomlfuse_parse::Offset::Minutes(m) => m,
                            }
                        }),
                    })
                },
                None => Raw::Str(String::new()),
            }
        },
        Holds::Array | Holds::ArrayOfTables => Raw::Array(e.children().map(raw_of).collect()),
        Holds::Table | Holds::InlineTable => {
            Raw::Table(
                e.children()
                    .map(|c| {
                        (
                            c.key().map(|k| text_of(k.name())).unwrap_or_default(),
                            raw_of(c),
                        )
                    })
                    .collect(),
            )
        },
    }
}

/// The first line an entry is written on.
fn line_at(bytes: &[u8], e: &Entry<'_, '_>) -> u32 {
    let at = e
        .key_span()
        .or_else(|| e.value_span())
        .or_else(|| e.children().next().and_then(|c| c.key_span()))
        .map(|r| r.start)
        .unwrap_or(0);
    line_of(bytes, at)
}

/// Read `bytes` as TOML through `tomlfuse-parse` and hand the root to `each`, or refuse the
/// file whole, by its name and the parser's reason. The one TOML read of the registry.
pub fn with_toml(path: &str, bytes: &[u8], each: impl FnOnce(Entry<'_, '_>) -> Carried) -> Carried {
    let mut nodes = vec![Node::EMPTY; nodes_for(bytes.len()).max(1)];
    match parse(
        bytes,
        Options::new(Version::V1_1_0),
        &mut nodes[..],
        &mut (),
    ) {
        Ok(doc) => each(doc.root()),
        Err(e) => {
            Carried {
                rows:     Vec::new(),
                refusals: vec![crate::Refusal::Unreadable {
                    place: Place::new(path, line_of(bytes, e.at)),
                    why:   format!("{}", e.kind),
                }],
            }
        },
    }
}

/// Table files: every top-level key an array of tables named for its kind, each table a row
/// whose key is its `id`. A top-level key that is no array of tables is refused by name.
pub struct Table;

impl Carrier for Table {
    fn form(&self) -> &'static str {
        "table file"
    }

    fn capacity(&self) -> Capacity {
        Capacity::Many
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        with_toml(path, bytes, |root| {
            let mut out = Carried::default();
            for top in root.children() {
                let name = top.key().map(|k| text_of(k.name())).unwrap_or_default();
                if top.holds() != Holds::ArrayOfTables {
                    out.refusals.push(crate::Refusal::NotRows {
                        name,
                        place: Place::new(path, line_at(bytes, &top)),
                    });
                    continue;
                }
                for table in top.children() {
                    out.rows.push(row_of(path, bytes, &name, table));
                }
            }
            out
        })
    }
}

fn row_of(path: &str, bytes: &[u8], kind: &str, table: Entry<'_, '_>) -> RawRow {
    let mut id = None;
    let mut fields = Vec::new();
    for c in table.children() {
        let k = c.key().map(|k| text_of(k.name())).unwrap_or_default();
        if k == "id" {
            id = Some(raw_of(c));
        } else {
            fields.push((k, raw_of(c)));
        }
    }
    RawRow {
        kind: kind.to_string(),
        id,
        fields,
        place: Place::new(path, line_at(bytes, &table)),
    }
}

/// A document's header: the text opens on a `+++` line and the header runs to the next; in
/// it one table, named for the row's kind, carries the row with its `id`. The kind is the
/// table's name, so a kind may declare a field called `kind`.
pub struct Header;

impl Carrier for Header {
    fn form(&self) -> &'static str {
        "document header"
    }

    fn capacity(&self) -> Capacity {
        Capacity::One
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        let unreadable = |why: &str| {
            Carried {
                rows:     Vec::new(),
                refusals: vec![crate::Refusal::Unreadable {
                    place: Place::new(path, 1),
                    why:   why.to_string(),
                }],
            }
        };
        let Some(rest) = bytes.strip_prefix(b"+++\n") else {
            return unreadable("no header: the text does not open on a `+++` line");
        };
        let Some(end) = rest.windows(5).position(|w| w == b"\n+++\n").map(|p| p + 1) else {
            return unreadable("the header is never closed by a `+++` line");
        };
        let header = &rest[.. end];
        let mut carried = with_toml(path, header, |root| {
            let tops: Vec<_> = root.children().collect();
            match tops.as_slice() {
                [only] if only.holds() == Holds::Table => {
                    let kind = only.key().map(|k| text_of(k.name())).unwrap_or_default();
                    Carried {
                        rows:     vec![row_of(path, header, &kind, *only)],
                        refusals: Vec::new(),
                    }
                },
                _ => {
                    Carried {
                        rows:     Vec::new(),
                        refusals: vec![crate::Refusal::Unreadable {
                            place: Place::new(path, 1),
                            why:   "a header holds one table, named for the row's kind".to_string(),
                        }],
                    }
                },
            }
        });
        // The header's lines are counted from the `+++` line.
        for r in &mut carried.rows {
            r.place = Place::new(path, r.place.line() + 1);
        }
        carried
    }
}

/// The TOML spelling of a raw value, for the fixtures that write rows.
pub fn toml_of(raw: &Raw) -> String {
    match raw {
        Raw::Str(s) => {
            let mut out = String::from("\"");
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        },
        Raw::Int(n) => n.to_string(),
        Raw::Float(x) => format!("{x:?}"),
        Raw::Bool(b) => b.to_string(),
        Raw::Moment(m) => {
            let mut s = String::new();
            if let Some((y, mo, d)) = m.date {
                s.push_str(&format!("{y:04}-{mo:02}-{d:02}"));
            }
            if let Some((h, mi, se, _)) = m.time {
                if !s.is_empty() {
                    s.push('T');
                }
                s.push_str(&format!("{h:02}:{mi:02}:{se:02}"));
            }
            match m.offset {
                Some(0) => s.push('Z'),
                Some(o) => {
                    s.push_str(&format!(
                        "{}{:02}:{:02}",
                        if o < 0 { '-' } else { '+' },
                        o.abs() / 60,
                        o.abs() % 60
                    ))
                },
                None => {},
            }
            s
        },
        Raw::Array(items) => {
            format!(
                "[{}]",
                items.iter().map(toml_of).collect::<Vec<_>>().join(", ")
            )
        },
        Raw::Table(kv) => {
            format!(
                "{{ {} }}",
                kv.iter()
                    .map(|(k, v)| format!("{k} = {}", toml_of(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
    }
}
