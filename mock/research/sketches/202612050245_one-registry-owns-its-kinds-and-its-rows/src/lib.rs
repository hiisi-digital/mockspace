//! Sketch: one registry owns its kinds table and its rows; every value is typed in one place
//! from the raw form every carrier hands back; a table carrier and a header carrier read
//! bytes through `tomlfuse-parse`; declarations fold across layers by the stack's merge rule;
//! and one contract suite holds every carrier to seven laws.
//!
//! What does not build, each with its control:
//!
//! A row cannot be moved to another registry: its fields are private.
//!
//! ```compile_fail,E0451
//! use sketch_one_registry_owns_its_kinds_and_its_rows::*;
//! fn moved<'r>(row: RowRef<'r>, other: &'r Registry<Closed>) -> RowRef<'r> {
//!     RowRef { registry: other, ..row }
//! }
//! ```
//!
//! A closed registry takes no row: the rules over the whole set have run.
//!
//! ```compile_fail,E0599
//! use sketch_one_registry_owns_its_kinds_and_its_rows::*;
//! let (kinds, _) = Kinds::with_builtins(&[]);
//! let mut reg = Registry::new(kinds).close();
//! reg.gather(&Origin::Own, &Table, "a.toml", b"");
//! ```
//!
//! A registry still gathering gives no row: a row read before the set is closed could be a
//! branch of a key, or a second of one id.
//!
//! ```compile_fail,E0599
//! use sketch_one_registry_owns_its_kinds_and_its_rows::*;
//! let (kinds, _) = Kinds::with_builtins(&[]);
//! let reg = Registry::new(kinds);
//! let _ = reg.row("vocab", "x");
//! ```
//!
//! A resolved value holds no expression.
//!
//! ```compile_fail,E0308
//! use sketch_one_registry_owns_its_kinds_and_its_rows::*;
//! let e = Expr::of("{{ reg::a::b }}").unwrap().unwrap();
//! let _v: Value<Resolved> = Value::Expr(e);
//! ```
//!
//! The controls, which build:
//!
//! ```
//! use sketch_one_registry_owns_its_kinds_and_its_rows::*;
//! let (kinds, _) = Kinds::with_builtins(&[]);
//! let mut reg = Registry::new(kinds);
//! reg.gather(
//!     &Origin::Own,
//!     &Table,
//!     "a.toml",
//!     b"[[vocab]]\nid = \"x\"\nname = \"X\"\nwhat = \"y\"\n",
//! );
//! let reg = reg.close();
//! assert_eq!(
//!     reg.row("vocab", "x").map(|r| r.kind().name.clone()),
//!     Some("vocab".to_string())
//! );
//! let e = Expr::of("{{ reg::a::b }}").unwrap().unwrap();
//! let _v: Value<Unresolved> = Value::Expr(e);
//! let _w: Value<Resolved> = Value::Integer(3);
//! ```

pub mod carrier;
pub mod contract;
pub mod decl;
pub mod fixtures;
pub mod registry;
mod typing;
pub mod value;

pub use carrier::{Capacity, Carried, Carrier, Header, Place, Raw, RawRow, Table};
pub use decl::{Kind, Kinds, Layer};
pub use registry::{Closed, Gathering, Origin, Refusal, Registry, RowId, RowRef, TextView};
pub use value::{Expr, Never, Resolved, Spell, Type, Unresolved, Value};
