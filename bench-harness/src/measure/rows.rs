//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One value of one measure of one arm at one seed, and the file of them.

use mockspace_bench_layout::MEASURES_HEADER;

/// One row of a run's
/// [`MEASURES_FILE`](mockspace_bench_layout::MEASURES_FILE).
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The arm, by the name it exports.
    pub arm:     String,
    /// The measure, by its declared name.
    pub measure: String,
    /// The index of the seed in the cell's sequence.
    pub index:   u64,
    /// The seed at that index.
    pub seed:    u64,
    /// The value.
    pub value:   f64,
}

/// The rows as the file holds them: the header, then one line a row. A value is
/// written in the shortest form that reads back as the same number.
#[must_use]
pub fn to_csv(rows: &[Row]) -> String {
    let mut out = format!("{MEASURES_HEADER}\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{},{},{}\n",
            r.arm, r.measure, r.index, r.seed, r.value
        ));
    }
    out
}

/// The rows of a measures file. A file whose first line is not the header, or a
/// row that does not read as five fields of the right kinds, is refused with its
/// line number: a value that read as something else would be pooled with the
/// rest and change every number drawn from them.
pub fn parse_csv(text: &str) -> Result<Vec<Row>, String> {
    let mut lines = text.lines().enumerate();
    match lines.next() {
        Some((_, h)) if h == MEASURES_HEADER => {},
        Some((_, h)) => {
            return Err(format!(
                "line 1 is `{h}`, not the header `{MEASURES_HEADER}`"
            ));
        },
        None => return Err("the file is empty, with no header".into()),
    }
    let mut rows = Vec::new();
    for (i, line) in lines {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        let bad = |what: &str| format!("line {}: {what}: `{line}`", i + 1);
        if f.len() != 5 {
            return Err(bad("not five fields"));
        }
        let value: f64 = f[4].parse().map_err(|_| bad("the value is not a number"))?;
        if !value.is_finite() {
            return Err(bad("the value is not finite"));
        }
        rows.push(Row {
            arm: f[0].to_string(),
            measure: f[1].to_string(),
            index: f[2]
                .parse()
                .map_err(|_| bad("the seed index is not a number"))?,
            seed: f[3].parse().map_err(|_| bad("the seed is not a number"))?,
            value,
        });
    }
    Ok(rows)
}
