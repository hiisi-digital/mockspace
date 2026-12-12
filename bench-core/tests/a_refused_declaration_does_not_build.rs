//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every declaration of measures the harness would refuse fails to build, each
//! with its own message: a name with a capital or a space, a unit with a space,
//! a name twice, a name of the harness's own, no measure at all, and a report
//! function returning another count of values than its list declares. The
//! compiler's words for each are in the `.stderr` beside the case, so a case
//! that fails for another reason fails this test.

#[test]
fn a_refused_declaration_does_not_build() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/*.rs");
}
