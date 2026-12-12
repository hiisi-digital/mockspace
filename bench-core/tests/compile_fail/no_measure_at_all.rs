//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

static NONE: Measures<0> = Measures::new([]);

fn main() {
    let _ = &NONE;
    let _: Option<(Measure, Unit, Depends, Better)> = None;
}
