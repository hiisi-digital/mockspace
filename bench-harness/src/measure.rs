//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Measures: the named quantities a run records of its arms, per seed.
//!
//! [`mockspace_bench_core::measure`] declares what a measure is: a name, a
//! unit, what it depends on and which way is better. Time and the hardware
//! counters are instances the harness reads itself; an arm declares more and
//! reports one value of each per seed through its `bench_measure` export. This
//! module is the harness side:
//!
//! - [`Decl`], a measure as the results write it, and [`Catalogue`], the
//!   measures of one cell, every arm agreeing on what a name means;
//! - [`seed_at`], the seed at an index of the cell's seed sequence, so runs on
//!   several machines measure distinct seeds and their values add up;
//! - the measure worker and the pass that runs it over every arm ([`worker`]);
//! - [`Row`] and [`MEASURES_FILE`](mockspace_bench_layout::MEASURES_FILE), the
//!   value of one measure of one arm at one seed;
//! - [`Entry`] and [`Analysis`], each arm's distribution of each measure with
//!   the 95% interval of its median, and the paired difference from the
//!   baseline over the seeds both measured;
//! - [`SummaryRow`] and
//!   [`MEASURE_SUMMARY_FILE`](mockspace_bench_layout::MEASURE_SUMMARY_FILE),
//!   the history rows, and [`pool`], the values of every run of a cell at one
//!   commit taken together: a measure that depends only on the seed across every
//!   machine class, one that depends on the machine within one;
//! - [`report`], the section of `report.md`.

mod catalogue;
mod history;
mod pool;
pub mod report;
mod rows;
mod stats;
pub mod worker;

#[cfg(test)]
mod tests;

pub use catalogue::{Catalogue, Decl, builtin_decls};
pub use history::{
    Moved,
    SummaryRow,
    detect_moves,
    load_cell as load_history,
    parse_summary,
    render_summary,
    summary_rows,
};
pub use pool::{Pooled, measured_indices, pool};
pub use rows::{Row, parse_csv, to_csv};
pub use stats::{Analysis, Delta, Entry};

pub use crate::core::measure::{Better, Depends};

/// What a cell's record, `meta.json`, holds of its measures, under the key
/// `measures`: whether the arms were timed, the measures the harness read
/// itself, the arms' own catalogue, the seed range, each arm's numbers, and
/// the arms the measure pass refused with why.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Group {
    /// Whether the arms were timed as well.
    pub timed:     bool,
    /// The measures the harness read itself: `time` where the arms were timed,
    /// and the counters where they were armed.
    pub harness:   Vec<Decl>,
    /// The measures the arms declare.
    pub catalogue: Catalogue,
    /// The seed range the run measured them at.
    pub seeds:     Seeds,
    /// Each arm's numbers and its difference from the baseline.
    pub analysis:  Analysis,
    /// The arms the measure pass refused, by path, with the reason.
    pub dropped:   Vec<(String, String)>,
}

/// The seeds a cell measures per run where its bench names none.
pub const DEFAULT_SEEDS: std::num::NonZeroUsize = std::num::NonZeroUsize::new(16).unwrap();

/// The seed at `index` of the sequence `master` opens: SplitMix64 over the
/// master advanced by the index, so every index has its own well-mixed seed and
/// two runs that measure the same index measure the same seed.
#[must_use]
pub const fn seed_at(master: u64, index: u64) -> u64 {
    let mut z = master.wrapping_add(index.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The range of seed indices one run of a cell measures, and the master seed
/// the indices are taken from. Made only by [`Seeds::block`], or read from a
/// record and checked as it is made, so its first index and its end both fit a
/// `u64` and it holds at least one index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "RawSeeds")]
pub struct Seeds {
    master: u64,
    start:  u64,
    count:  u64,
}

/// A seed range as a record holds it, before it is checked.
#[derive(serde::Deserialize)]
struct RawSeeds {
    master: u64,
    start:  u64,
    count:  u64,
}

impl TryFrom<RawSeeds> for Seeds {
    type Error = String;

    fn try_from(r: RawSeeds) -> Result<Self, Self::Error> {
        std::num::NonZeroU64::new(r.count)
            .and_then(|count| Seeds::range(r.master, r.start, count))
            .ok_or_else(|| {
                format!(
                    "seeds from {} for {} is no range of indices",
                    r.start, r.count
                )
            })
    }
}

impl Seeds {
    /// `count` indices from `start`. `None` where the range's end does not fit
    /// a `u64`.
    #[must_use]
    pub const fn range(master: u64, start: u64, count: std::num::NonZeroU64) -> Option<Seeds> {
        let count = count.get();
        if start.checked_add(count).is_none() {
            return None;
        }
        Some(Seeds {
            master,
            start,
            count,
        })
    }

    /// The range a run takes: `count` indices from block `block`, where a block
    /// is `count` indices wide, so two machines given two blocks measure
    /// disjoint seeds. `None` where the block's end does not fit a `u64`.
    #[must_use]
    pub const fn block(master: u64, block: u64, count: std::num::NonZeroU64) -> Option<Seeds> {
        match block.checked_mul(count.get()) {
            Some(start) => Seeds::range(master, start, count),
            None => None,
        }
    }

    /// The master seed.
    #[must_use]
    pub const fn master(&self) -> u64 {
        self.master
    }

    /// The first index.
    #[must_use]
    pub const fn start(&self) -> u64 {
        self.start
    }

    /// How many indices.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// The indices, first to last.
    #[must_use]
    pub const fn indices(&self) -> std::ops::Range<u64> {
        self.start .. self.start + self.count
    }

    /// Whether `index` is one of the range's.
    #[must_use]
    pub const fn contains(&self, index: u64) -> bool {
        index >= self.start && index - self.start < self.count
    }

    /// Every index of the range with its seed.
    pub fn iter(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.indices().map(|i| (i, seed_at(self.master, i)))
    }

    /// The range a run takes when it is given no block: the first block of
    /// `count` indices that no earlier run of the cell at this commit measured,
    /// on any machine class. `measured` holds the indices measured so far.
    /// `None` only where every block that fits a `u64` is touched.
    #[must_use]
    pub fn next_free(
        master: u64,
        count: std::num::NonZeroU64,
        measured: &std::collections::BTreeSet<u64>,
    ) -> Option<Seeds> {
        let mut block = 0u64;
        loop {
            let s = Seeds::block(master, block, count)?;
            if measured.range(s.indices()).next().is_none() {
                return Some(s);
            }
            block = block.checked_add(1)?;
        }
    }
}
