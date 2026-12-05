//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The row, the kind and the registry that owns them, every value typed in one place.
//!
//! What does not build, each guarantee with its refusal.
//!
//! A row cannot be moved to another registry: its fields are private.
//!
//! ```compile_fail,E0451
//! use mockspace_registry::typed::*;
//! fn moved<'r>(row: RowRef<'r>, other: &'r Registry<Closed>) -> RowRef<'r> {
//!     RowRef { registry: other, ..row }
//! }
//! ```
//!
//! A closed registry takes no source: the rules over the whole set have run.
//!
//! ```compile_fail,E0599
//! use mockspace_registry::typed::*;
//! let (kinds, _) = Kinds::from_layers(&[]);
//! let mut closed = Registry::new(kinds).close();
//! closed.gather(&Origin::Own, &Table, "a.toml", b"");
//! ```
//!
//! A registry still gathering gives no row.
//!
//! ```compile_fail,E0599
//! use mockspace_registry::typed::*;
//! let (kinds, _) = Kinds::from_layers(&[]);
//! let gathering = Registry::new(kinds);
//! let _ = gathering.row("vocab", "a");
//! ```
//!
//! A resolved value holds no expression.
//!
//! ```compile_fail,E0308
//! use mockspace_registry::typed::*;
//! let e = Expr::of("{{ reg::a::b }}").unwrap().unwrap();
//! let v: Value<Resolved> = Value::Expr(e);
//! ```
//!
//! The controls, each building what the refusals above refuse.
//!
//! ```
//! use mockspace_registry::typed::*;
//! let (kinds, _) = Kinds::from_layers(&[]);
//! let mut gathering = Registry::new(kinds);
//! gathering.gather(
//!     &Origin::Own,
//!     &Table,
//!     "a.toml",
//!     b"[[vocab]]\nid = \"a\"\nname = \"A\"\nwhat = \"one\"\n",
//! );
//! let closed = gathering.close();
//! let row = closed.row("vocab", "a").unwrap();
//! fn kept<'r>(row: RowRef<'r>, _other: &'r Registry<Closed>) -> RowRef<'r> {
//!     row
//! }
//! assert_eq!(kept(row, &closed).id().key(), "a");
//! let e = Expr::of("{{ reg::a::b }}").unwrap().unwrap();
//! let v: Value<Unresolved> = Value::Expr(e);
//! assert_eq!(v.text(), "{{ reg::a::b }}");
//! ```

mod carrier;
#[cfg(any(test, feature = "test-support"))]
pub mod contract;
mod decl;
mod kinds;
mod raw;
mod refusal;
mod refusal_text;
mod registry;
mod row;
mod rowtype;
mod table;
mod text;
mod typing;
mod value;
mod written;

pub use carrier::*;
pub(crate) use decl::fold_name;
pub use decl::{FieldDecl, KindDecl, Layer, fields_of};
pub use kinds::*;
pub use raw::*;
pub use refusal::*;
pub use registry::*;
pub use row::*;
pub use table::*;
pub use text::*;
pub(crate) use typing::Misfit;
pub use value::*;
pub use written::{WrittenString, strings_written};
