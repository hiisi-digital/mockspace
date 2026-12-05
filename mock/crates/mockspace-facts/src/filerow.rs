//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reader of a file that is one row: a tree of files with no structure, each named for what it
//! holds.

use crate::row::{Read, Refusal, Row, RowReader, Value};

/// A whole file as one row of the space the config names. Its `key` is the file's name up to the
/// first dot, and its `text` is the file's text.
pub struct FileRow;

impl RowReader for FileRow {
    fn name(&self) -> &str {
        "file-row"
    }

    fn keyed_by_file(&self) -> bool {
        true
    }

    fn read(&self, file: &str, bytes: &[u8], space: &str) -> Result<Read, Refusal> {
        let refuse = |reason: &str| {
            Refusal {
                file:   file.to_string(),
                reason: reason.to_string(),
            }
        };
        if space.is_empty() {
            return Err(refuse(
                "a source read as file rows names its space and this one names none",
            ));
        }
        let text = core::str::from_utf8(bytes).map_err(|_| refuse("not UTF-8"))?;
        let name = file.rsplit('/').next().unwrap_or(file);
        let key = match name.split('.').next() {
            Some(k) if !k.is_empty() => k,
            _ => name,
        };
        Ok(Read {
            rows:  vec![Row {
                space:  space.to_string(),
                fields: vec![
                    ("key".to_string(), Value::Text(key.to_string())),
                    ("text".to_string(), Value::Text(text.to_string())),
                ],
            }],
            loose: Vec::new(),
        })
    }
}
