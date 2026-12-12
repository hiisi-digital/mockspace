//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

const T: Measure = Measure::new("time", Unit::NANOSECONDS, Depends::Machine, Better::Lower);
static TAKEN: Measures<1> = Measures::new([T]);

fn main() {
    let _ = &TAKEN;
}
