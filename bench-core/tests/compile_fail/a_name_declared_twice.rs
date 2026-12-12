//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

const A: Measure = Measure::new("error", Unit::RATIO, Depends::Seed, Better::Lower);
static TWICE: Measures<2> = Measures::new([A, A]);

fn main() {
    let _ = &TWICE;
}
