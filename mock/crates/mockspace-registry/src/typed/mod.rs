//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The row, the kind and the registry that owns them, every value typed in one place.

mod carrier;
mod decl;
mod kinds;
mod raw;
mod refusal;
mod table;
mod typing;
mod value;

pub use carrier::*;
pub use decl::{FieldDecl, KindDecl, Layer, fields_of};
pub use kinds::*;
pub use raw::*;
pub use refusal::*;
pub use table::*;
pub use value::*;
