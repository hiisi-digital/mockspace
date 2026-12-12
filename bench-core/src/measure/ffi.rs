//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! How an arm hands its measures to the harness across the dylib boundary: the
//! two exports, their types, and the macro that writes both.

use super::{Measure, Measures};

/// An arm's list of measures as it crosses the boundary: a pointer to the first
/// and how many, returned by value so the export writes through no pointer the
/// harness hands it.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeasureList {
    /// The first measure of a static list.
    pub ptr: *const Measure,
    /// How many.
    pub len: usize,
}

impl MeasureList {
    /// The list of a static [`Measures`].
    #[must_use]
    pub const fn of<const K: usize>(measures: &'static Measures<K>) -> Self {
        let s = measures.as_slice();
        MeasureList {
            ptr: s.as_ptr(),
            len: s.len(),
        }
    }
}

/// What an arm exports as `bench_measures`: its list.
pub type MeasuresFn = extern "C" fn() -> MeasureList;

/// What an arm exports as `bench_measure`: one value per declared measure for
/// one seed, written to `values`. `input` and `input_len` are the bytes the
/// bench's routine built from `seed`, and `n` the point.
pub type MeasureFn = unsafe extern "C" fn(
    seed: u64,
    input: *const u8,
    input_len: usize,
    n: usize,
    values: *mut f64,
);

/// Ties a report function's values to the list it reports: one value per
/// declared measure, in its order, as the types say. Used by
/// [`export_measures!`](crate::export_measures).
#[inline(always)]
#[must_use]
pub const fn values<const K: usize>(_measures: &Measures<K>, values: [f64; K]) -> [f64; K] {
    values
}

/// Export an arm's measures: the list as `bench_measures` and the report
/// function as `bench_measure`.
///
/// `$list` is a `static` [`Measures`]; `$report` a function
/// `fn(seed: u64, input: &[u8], n: usize) -> [f64; K]` returning one value per
/// declared measure, in the list's order, for the seed. A count that differs
/// from the list's does not build. A value must be finite; the harness refuses
/// an arm that reports otherwise.
///
/// ```ignore
/// use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};
///
/// const SETTLE: Measure = Measure::new("settle_time", Unit::new("sim_s"), Depends::Seed, Better::Lower);
/// const ERROR: Measure = Measure::new("error_rate", Unit::RATIO, Depends::Seed, Better::Lower);
/// static MEASURES: Measures<2> = Measures::new([SETTLE, ERROR]);
///
/// fn report(seed: u64, _input: &[u8], n: usize) -> [f64; 2] {
///     let run = simulate(seed, n);
///     [run.settle_s, run.error_rate]
/// }
///
/// mockspace_bench_core::export_measures!(MEASURES, report);
/// ```
#[macro_export]
macro_rules! export_measures {
    ($list:path, $report:path) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn bench_measures() -> $crate::measure::MeasureList {
            $crate::measure::MeasureList::of(&$list)
        }

        /// # Safety
        ///
        /// `input` points at `input_len` readable bytes and `values` at one
        /// writable `f64` per declared measure.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn bench_measure(
            seed: u64,
            input: *const u8,
            input_len: usize,
            n: usize,
            values: *mut f64,
        ) {
            let input = if input_len == 0 {
                &[][..]
            } else {
                // SAFETY: the caller's contract.
                unsafe { ::core::slice::from_raw_parts(input, input_len) }
            };
            let out = $crate::measure::values(&$list, $report(seed, input, n));
            // SAFETY: the caller's contract: room for one value per measure.
            unsafe { ::core::ptr::copy_nonoverlapping(out.as_ptr(), values, out.len()) };
        }
    };
}
