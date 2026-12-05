//! Does the shape of design round `202612050145-wbph` compile and hold?
//!
//! Three questions, each with a case that must fail:
//!
//! 1. A row can be built only from a kind the kinds table declares. A bare kind name builds no
//!    row, and a row cannot outlive the table it was built from (the two doc tests marked
//!    `compile_fail` on [`Row`]).
//! 2. Every carrier reads through one trait, [`Carrier`], that hands rows back with where each
//!    was read and owns no identity of its own.
//! 3. One contract suite, [`contract::suite`], is instantiated by every carrier, and a carrier
//!    that breaks a law is refused by it (`tests::a_carrier_that_breaks_a_law_is_refused`).
//!
//! No text is parsed here. A carrier of the sketch reads an already split stand-in for its
//! file, so the sketch writes no reader of TOML or of a header: those are the carriers of later
//! rounds, read through `tomlfuse-parse`.

use std::collections::BTreeMap;

/// The fixed vocabulary of what a field holds. Fixed on purpose: it is the engine's own set of
/// value shapes, not content, and a kind of content is a row of a declared kind instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Text,
    Integer,
    Boolean,
    /// One row of the kind named by the field's declaration.
    Row,
}

/// One value, of the shape its field declares.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    Text(String),
    Integer(i64),
    Boolean(bool),
    /// A row's key, unresolved; resolving it is the resolver's, not the reader's.
    Row(String),
}

impl Value {
    fn shape(&self) -> Shape {
        match self {
            Value::Text(_) => Shape::Text,
            Value::Integer(_) => Shape::Integer,
            Value::Boolean(_) => Shape::Boolean,
            Value::Row(_) => Shape::Row,
        }
    }
}

/// A declared kind: its name and the shape of each field it declares.
#[derive(Debug)]
pub struct Kind {
    name:   String,
    fields: BTreeMap<String, Shape>,
}

impl Kind {
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Every kind the schema sources declare. Derived from the declarations, never written by hand.
#[derive(Debug, Default)]
pub struct Kinds {
    by_name: BTreeMap<String, Kind>,
}

/// Why a row could not be built. Each says what and where by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    UndeclaredKind {
        kind: String,
        at:   Place,
    },
    UndeclaredField {
        kind:  String,
        field: String,
        at:    Place,
    },
    WrongShape {
        kind:  String,
        field: String,
        wants: Shape,
        at:    Place,
    },
}

/// Where a row was read: a place to look, never part of what the row is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub file: String,
    pub line: u32,
}

impl Kinds {
    /// Declares a kind. In the design this is what reading a schema file does.
    pub fn declare(&mut self, name: &str, fields: &[(&str, Shape)]) {
        let fields = fields.iter().map(|(n, s)| ((*n).to_string(), *s)).collect();
        self.by_name.insert(name.to_string(), Kind {
            name: name.to_string(),
            fields,
        });
    }

    /// The one way a row comes to be: through the table, which names an undeclared kind, an
    /// undeclared field and a value of the wrong shape.
    pub fn row<'k>(
        &'k self,
        kind: &str,
        key: &str,
        fields: Vec<(String, Value)>,
        at: Place,
    ) -> Result<Row<'k>, Refusal> {
        let Some(k) = self.by_name.get(kind) else {
            return Err(Refusal::UndeclaredKind {
                kind: kind.to_string(),
                at,
            });
        };
        let mut held = BTreeMap::new();
        for (name, value) in fields {
            match k.fields.get(&name) {
                None => {
                    return Err(Refusal::UndeclaredField {
                        kind: kind.to_string(),
                        field: name,
                        at,
                    });
                },
                Some(wants) if *wants != value.shape() => {
                    return Err(Refusal::WrongShape {
                        kind: kind.to_string(),
                        field: name,
                        wants: *wants,
                        at,
                    });
                },
                Some(_) => {
                    held.insert(name, value);
                },
            }
        }
        Ok(Row {
            id: RowId {
                kind: k,
                key:  key.to_string(),
            },
            fields: held,
            at,
        })
    }
}

/// What a row is: its kind and its key. Compared by the kind's name and the key; the file it was
/// read from is no part of it.
#[derive(Debug, Clone)]
pub struct RowId<'k> {
    kind: &'k Kind,
    key:  String,
}

impl PartialEq for RowId<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.kind.name == other.kind.name && self.key == other.key
    }
}
impl Eq for RowId<'_> {}
impl PartialOrd for RowId<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for RowId<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.kind.name, &self.key).cmp(&(&other.kind.name, &other.key))
    }
}

/// One row, built only by [`Kinds::row`].
///
/// A bare kind name builds no row:
///
/// ```compile_fail,E0451
/// use sketch_a_row_is_built_only_from_a_declared_kind::*;
/// let row = Row { id: todo!(), fields: Default::default(), at: Place { file: "a".into(), line: 1 } };
/// ```
///
/// Nor does a row outlive the table it was built from:
///
/// ```compile_fail,E0597
/// use sketch_a_row_is_built_only_from_a_declared_kind::*;
/// let row = {
///     let mut kinds = Kinds::default();
///     kinds.declare("ticket", &[]);
///     kinds.row("ticket", "one", vec![], Place { file: "a".into(), line: 1 }).unwrap()
/// };
/// let _ = row.id();
/// ```
///
/// The control, which builds:
///
/// ```
/// use sketch_a_row_is_built_only_from_a_declared_kind::*;
/// let mut kinds = Kinds::default();
/// kinds.declare("ticket", &[]);
/// let row = kinds
///     .row("ticket", "one", vec![], Place {
///         file: "a".into(),
///         line: 1,
///     })
///     .unwrap();
/// assert_eq!(row.id().key(), "one");
/// ```
#[derive(Debug, Clone)]
pub struct Row<'k> {
    id:     RowId<'k>,
    fields: BTreeMap<String, Value>,
    at:     Place,
}

impl<'k> Row<'k> {
    pub fn id(&self) -> &RowId<'k> {
        &self.id
    }

    pub fn field(&self, name: &str) -> Option<&Value> {
        self.fields.get(name)
    }

    pub fn at(&self) -> &Place {
        &self.at
    }
}

impl RowId<'_> {
    pub fn kind(&self) -> &str {
        &self.kind.name
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

/// What one carrier hands back for one file: the rows it read, each with its place, and what it
/// refused, each by name. It never drops a second row of one id; that judgement is the
/// registry's, over every carrier at once.
#[derive(Debug, Default)]
pub struct Read<'k> {
    pub rows:     Vec<Row<'k>>,
    pub refusals: Vec<Refusal>,
}

/// The one reader every carrier implements: entries of a table file, the header of a document, a
/// row file beside a file that carries none.
pub trait Carrier {
    /// The file as this carrier holds it. A real carrier takes bytes; the sketch takes the
    /// stand-in its fixture writes.
    type File;

    fn read<'k>(&self, kinds: &'k Kinds, path: &str, file: &Self::File) -> Read<'k>;
}

/// What the contract suite asks of a carrier besides reading: to write rows in its own form, so
/// the suite can hold it to what it read back.
pub trait Fixture: Carrier {
    /// Writes the rows, each a kind, a key and its fields, as one file of this carrier.
    fn write(&self, rows: &[Spec]) -> Self::File;
}

/// A row as the suite writes it.
#[derive(Debug, Clone)]
pub struct Spec {
    pub kind:   &'static str,
    pub key:    &'static str,
    pub fields: Vec<(&'static str, Value)>,
}

pub mod contract {
    //! The laws every carrier is held to, as one generic suite.

    use super::*;

    fn kinds() -> Kinds {
        let mut k = Kinds::default();
        k.declare("ticket", &[
            ("title", Shape::Text),
            ("rank", Shape::Integer),
            ("open", Shape::Boolean),
            ("needs", Shape::Row),
        ]);
        k.declare("note", &[("title", Shape::Text)]);
        k
    }

    fn every_shape() -> Spec {
        Spec {
            kind:   "ticket",
            key:    "one",
            fields: vec![
                ("title", Value::Text("first".into())),
                ("rank", Value::Integer(3)),
                ("open", Value::Boolean(true)),
                ("needs", Value::Row("two".into())),
            ],
        }
    }

    /// Runs every law over `carrier`, and says which broke.
    pub fn suite<C: Fixture>(carrier: &C) -> Result<(), String> {
        let k = kinds();

        // A row of every field shape reads back equal, with a place in the file it came from.
        let spec = every_shape();
        let read = carrier.read(&k, "a.file", &carrier.write(std::slice::from_ref(&spec)));
        if !read.refusals.is_empty() || read.rows.len() != 1 {
            return Err(format!("round trip: {:?}", read.refusals));
        }
        let row = &read.rows[0];
        for (name, value) in &spec.fields {
            if row.field(name) != Some(value) {
                return Err(format!(
                    "round trip: `{name}` read as {:?}",
                    row.field(name)
                ));
            }
        }
        if row.at().file != "a.file" {
            return Err("a row's place is not the file it was read from".into());
        }

        // The same row read from another file is the same row: the file is no part of it.
        let elsewhere = carrier.read(&k, "b.file", &carrier.write(std::slice::from_ref(&spec)));
        if elsewhere.rows.first().map(Row::id) != Some(row.id()) {
            return Err("the file a row is read from changed what it is".into());
        }

        // Two rows of one id in one file are both handed back; the registry judges them.
        let twice = carrier.read(&k, "c.file", &carrier.write(&[spec.clone(), spec.clone()]));
        if twice.rows.len() != 2 {
            return Err(format!(
                "a second row of one id was dropped: {} rows",
                twice.rows.len()
            ));
        }

        // An undeclared kind, an undeclared field and a value of the wrong shape each fail by name.
        let refused = [
            Spec {
                kind:   "nothing",
                key:    "x",
                fields: vec![],
            },
            Spec {
                kind:   "note",
                key:    "x",
                fields: vec![("rank", Value::Integer(1))],
            },
            Spec {
                kind:   "note",
                key:    "x",
                fields: vec![("title", Value::Integer(1))],
            },
        ];
        for (spec, wants) in refused
            .iter()
            .zip(["UndeclaredKind", "UndeclaredField", "WrongShape"])
        {
            let read = carrier.read(&k, "d.file", &carrier.write(std::slice::from_ref(spec)));
            let named = read
                .refusals
                .iter()
                .any(|r| format!("{r:?}").starts_with(wants));
            if !read.rows.is_empty() || !named {
                return Err(format!(
                    "{wants} was not refused by name: {:?}",
                    read.refusals
                ));
            }
        }
        Ok(())
    }
}

/// A carrier standing for entries of a table file: any number of rows of any kinds in one file.
pub struct Table;

/// A carrier standing for a document header: exactly the rows one header holds.
pub struct Header;

impl Carrier for Table {
    type File = Vec<(String, String, Vec<(String, Value)>)>;

    fn read<'k>(&self, kinds: &'k Kinds, path: &str, file: &Self::File) -> Read<'k> {
        let mut out = Read::default();
        for (i, (kind, key, fields)) in file.iter().enumerate() {
            let at = Place {
                file: path.to_string(),
                line: i as u32 + 1,
            };
            match kinds.row(kind, key, fields.clone(), at) {
                Ok(row) => out.rows.push(row),
                Err(why) => out.refusals.push(why),
            }
        }
        out
    }
}

impl Fixture for Table {
    fn write(&self, rows: &[Spec]) -> Self::File {
        rows.iter()
            .map(|s| {
                let f = s
                    .fields
                    .iter()
                    .map(|(n, v)| ((*n).to_string(), v.clone()))
                    .collect();
                (s.kind.to_string(), s.key.to_string(), f)
            })
            .collect()
    }
}

impl Carrier for Header {
    /// One header a document: its kind, its key and its fields.
    type File = Vec<BTreeMap<String, Value>>;

    fn read<'k>(&self, kinds: &'k Kinds, path: &str, file: &Self::File) -> Read<'k> {
        let mut out = Read::default();
        for header in file {
            let text = |k: &str| {
                match header.get(k) {
                    Some(Value::Text(t)) => t.clone(),
                    _ => String::new(),
                }
            };
            let fields = header
                .iter()
                .filter(|(k, _)| k.as_str() != "kind" && k.as_str() != "key")
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            match kinds.row(&text("kind"), &text("key"), fields, Place {
                file: path.to_string(),
                line: 1,
            }) {
                Ok(row) => out.rows.push(row),
                Err(why) => out.refusals.push(why),
            }
        }
        out
    }
}

impl Fixture for Header {
    fn write(&self, rows: &[Spec]) -> Self::File {
        rows.iter()
            .map(|s| {
                let mut h: BTreeMap<String, Value> = s
                    .fields
                    .iter()
                    .map(|(n, v)| ((*n).to_string(), v.clone()))
                    .collect();
                h.insert("kind".into(), Value::Text(s.kind.into()));
                h.insert("key".into(), Value::Text(s.key.into()));
                h
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_carrier_holds_every_law() {
        contract::suite(&Table).unwrap();
    }

    #[test]
    fn the_header_carrier_holds_every_law() {
        contract::suite(&Header).unwrap();
    }

    /// A carrier that drops a second row of one id, as today's loader does before the registry
    /// sees it. The suite must refuse it, or it proves nothing.
    struct Dedupes;

    impl Carrier for Dedupes {
        type File = <Table as Carrier>::File;

        fn read<'k>(&self, kinds: &'k Kinds, path: &str, file: &Self::File) -> Read<'k> {
            let mut out = Table.read(kinds, path, file);
            out.rows.dedup_by(|a, b| a.id() == b.id());
            out
        }
    }

    impl Fixture for Dedupes {
        fn write(&self, rows: &[Spec]) -> Self::File {
            Table.write(rows)
        }
    }

    /// A carrier that gives every row the same place, so the file it came from is lost.
    struct NoPlace;

    impl Carrier for NoPlace {
        type File = <Table as Carrier>::File;

        fn read<'k>(&self, kinds: &'k Kinds, _path: &str, file: &Self::File) -> Read<'k> {
            Table.read(kinds, "somewhere", file)
        }
    }

    impl Fixture for NoPlace {
        fn write(&self, rows: &[Spec]) -> Self::File {
            Table.write(rows)
        }
    }

    #[test]
    fn a_carrier_that_breaks_a_law_is_refused() {
        let dedupes = contract::suite(&Dedupes).unwrap_err();
        assert!(dedupes.contains("was dropped"), "{dedupes}");
        let no_place = contract::suite(&NoPlace).unwrap_err();
        assert!(no_place.contains("place"), "{no_place}");
    }

    #[test]
    fn a_registry_holds_the_rows_of_every_carrier_by_id_and_finds_the_second() {
        let mut kinds = Kinds::default();
        kinds.declare("ticket", &[("title", Shape::Text)]);
        let a = Table.read(
            &kinds,
            "a.toml",
            &Table.write(&[Spec {
                kind:   "ticket",
                key:    "one",
                fields: vec![],
            }]),
        );
        let b = Header.read(
            &kinds,
            "one.md",
            &Header.write(&[Spec {
                kind:   "ticket",
                key:    "one",
                fields: vec![],
            }]),
        );
        let mut by_id: BTreeMap<RowId<'_>, Vec<Place>> = BTreeMap::new();
        for row in a.rows.iter().chain(&b.rows) {
            by_id
                .entry(row.id().clone())
                .or_default()
                .push(row.at().clone());
        }
        assert_eq!(by_id.len(), 1, "one id across two carriers");
        assert_eq!(
            by_id.values().next().unwrap().len(),
            2,
            "and both places are kept for the finding"
        );
    }
}
