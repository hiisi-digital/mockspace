//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

const ERR: Measure = Measure::new("error", Unit::RATIO, Depends::Seed, Better::Lower);
static MEASURES: Measures<1> = Measures::new([ERR]);

fn report(_seed: u64, _input: &[u8], _n: usize) -> [f64; 2] {
    [0.0, 0.0]
}

mockspace_bench_core::export_measures!(MEASURES, report);

fn main() {}
