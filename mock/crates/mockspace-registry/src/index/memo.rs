//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The keeper of one call, for a load handed none: its entries last as long as the call, so a load
//! that runs to a fixed point reads each source at most once.

use std::collections::BTreeMap;
use std::sync::Mutex;

use mockspace_verdicts::VerdictCache;

#[derive(Default)]
pub(crate) struct Memo {
    saved: Mutex<BTreeMap<String, String>>,
}

impl VerdictCache for Memo {
    /// Each part with its length before it, so two splittings of the same bytes are two keys.
    fn digest(&self, parts: &[&[u8]]) -> String {
        parts
            .iter()
            .map(|p| format!("{}:{}", p.len(), String::from_utf8_lossy(p)))
            .collect::<Vec<_>>()
            .join("|")
    }

    fn replay(&self, key: &str) -> Option<String> {
        self.saved
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
            .cloned()
    }

    fn remember(&self, key: &str, encoded: &str) {
        self.saved
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key.to_string(), encoded.to_string());
    }
}
