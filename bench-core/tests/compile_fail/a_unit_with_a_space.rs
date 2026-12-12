//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

const BAD: Unit = Unit::new("sim s");

fn main() {
    let _ = BAD;
    let _: Option<(Measure, Measures<1>, Depends, Better)> = None;
}
