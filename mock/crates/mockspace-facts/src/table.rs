//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reader of table files: a TOML file whose top-level keys are arrays of tables, each table a
//! row.

use tomlfuse_parse::Holds;

use crate::row::{Loose, Read, Refusal, Row, RowReader};
use crate::toml::{key_of, value_of, with_toml};

// FIXME(the_facts_crate_s_own_reader_of_table_files_may_be_replaced): the registry's reader of rows may
// replace this one, with the differential test kept, once it stands apart from the registry's row type.
/// A TOML file of arrays of tables, `[[space]]`, each table one row of that space. A top-level key
/// that is no array of tables is a [`Loose`], never dropped.
pub struct TableFile;

impl RowReader for TableFile {
    fn name(&self) -> &str {
        "table-file"
    }

    fn read(&self, file: &str, bytes: &[u8], _space: &str) -> Result<Read, Refusal> {
        with_toml(bytes, |root| {
            let mut out = Read::default();
            for top in root.children() {
                let name = key_of(&top);
                if top.holds() != Holds::ArrayOfTables {
                    let holds = match top.holds() {
                        Holds::Table | Holds::InlineTable => "table",
                        Holds::Array | Holds::ArrayOfTables => "array",
                        Holds::Scalar => "scalar",
                    };
                    out.loose.push(Loose {
                        key: name,
                        holds,
                    });
                    continue;
                }
                for table in top.children() {
                    out.rows.push(Row {
                        space:  name.clone(),
                        fields: table
                            .children()
                            .map(|c| (key_of(&c), value_of(c)))
                            .collect(),
                    });
                }
            }
            out
        })
        .map_err(|reason| {
            Refusal {
                file: file.to_string(),
                reason,
            }
        })
    }
}
