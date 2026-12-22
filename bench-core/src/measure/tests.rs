//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[test]
fn a_name_is_lowercase_snake_and_bounded() {
    for ok in ["time", "settle_time", "p99", "a", "error_rate_2"] {
        assert!(is_name(ok.as_bytes()), "{ok}");
    }
    let long = [b'a'; NAME_MAX + 1];
    for bad in ["", "Time", "2fast", "_x", "with space", "a,b", "a-b", "a.b", "ä"] {
        assert!(!is_name(bad.as_bytes()), "{bad}");
    }
    assert!(is_name(&long[.. NAME_MAX]));
    assert!(!is_name(&long));
}

#[test]
fn a_unit_carries_no_delimiter() {
    for ok in ["ns", "s", "B", "1", "%", "sim_s", "px/frame", "m^2"] {
        assert!(is_unit(ok.as_bytes()), "{ok}");
    }
    for bad in ["", "two words", "a,b", "a\tb", "\"q\"", "a\\b", "seventeen_letters"] {
        assert!(!is_unit(bad.as_bytes()), "{bad}");
    }
}

#[test]
fn the_harness_readings_are_measures() {
    let names: [&str; 3] = [BUILTIN[0].name(), BUILTIN[1].name(), BUILTIN[2].name()];
    assert_eq!(names, ["time", "instructions", "cycles"]);
    assert_eq!(TIME.unit(), "ns");
    assert_eq!(TIME.depends(), Depends::Machine);
    assert_eq!(TIME.better(), Better::Lower);
}

/// Every value of a vocabulary reads back from its word and from its code, and
/// no two share either; a word or code outside it reads as nothing.
#[test]
fn a_word_and_a_code_read_back_as_their_value() {
    fn check<T: Copy + PartialEq + core::fmt::Debug>(
        all: &[T],
        word: fn(T) -> &'static str,
        from_word: fn(&str) -> Option<T>,
        code: fn(T) -> u8,
        of_code: fn(u8) -> Option<T>,
    ) {
        for (i, v) in all.iter().enumerate() {
            assert_eq!(from_word(word(*v)), Some(*v));
            assert_eq!(of_code(code(*v)), Some(*v));
            for w in &all[i + 1 ..] {
                assert_ne!(word(*v), word(*w));
                assert_ne!(code(*v), code(*w));
            }
        }
        assert_eq!(from_word("Seed"), None);
        assert_eq!(from_word(""), None);
        assert_eq!(of_code(u8::MAX), None);
    }
    check(
        Depends::ALL,
        Depends::word,
        Depends::from_word,
        Depends::code,
        Depends::of_code,
    );
    check(
        Better::ALL,
        Better::word,
        Better::from_word,
        Better::code,
        Better::of_code,
    );
    assert_eq!(Depends::ALL.len(), 2);
    assert_eq!(Better::ALL.len(), 3);
}

/// What a dylib hands over is checked again: a measure whose bytes were
/// written past `new` (a hand-written arm) with a bad name, unit or code is
/// refused, and a good one comes back whole.
#[test]
fn a_measure_read_from_an_arm_is_checked_again() {
    const GOOD: Measure = Measure::new("recall", Unit::RATIO, Depends::Seed, Better::Higher);
    // SAFETY: every text here points at a `&'static str`.
    let back = unsafe { Measure::read(&GOOD) }.expect("a good measure reads back");
    assert_eq!(back.name(), "recall");
    assert_eq!(back.better(), Better::Higher);

    let mut bad_name = GOOD;
    bad_name.name = Text::of("Recall");
    let mut bad_unit = GOOD;
    bad_unit.unit = Unit(Text::of("a b"));
    let mut bad_depends = GOOD;
    bad_depends.depends = 7;
    let mut bad_better = GOOD;
    bad_better.better = 3;
    for (what, m) in [
        ("name", bad_name),
        ("unit", bad_unit),
        ("depends", bad_depends),
        ("better", bad_better),
    ] {
        // SAFETY: as above.
        assert!(
            unsafe { Measure::read(&m) }.is_none(),
            "a bad {what} is refused"
        );
    }
}

static TWO: Measures<2> = Measures::new([
    Measure::new("error", Unit::RATIO, Depends::Seed, Better::Lower),
    Measure::new("peak", Unit::BYTES, Depends::Machine, Better::Lower),
]);

fn report(seed: u64, input: &[u8], n: usize) -> [f64; 2] {
    [seed as f64 + input.len() as f64, n as f64]
}

mod exported {
    crate::export_measures!(super::TWO, super::report);
}

/// The two exports carry the list and the values through the dylib's calling
/// convention exactly as the harness calls them.
#[test]
fn the_exports_hand_over_the_list_and_one_value_per_measure() {
    let list = exported::bench_measures();
    assert_eq!(list.len, 2);
    // SAFETY: `bench_measures` returned the static list's pointer and length.
    let list = unsafe { core::slice::from_raw_parts(list.ptr, list.len) };
    assert_eq!(list[0].name(), "error");
    assert_eq!(list[1].unit(), "B");

    let input = [1u8, 2, 3];
    let mut values = [f64::NAN; 2];
    // SAFETY: three readable input bytes, room for two values.
    unsafe { exported::bench_measure(40, input.as_ptr(), input.len(), 9, values.as_mut_ptr()) };
    assert_eq!(values, [43.0, 9.0]);

    let mut empty = [f64::NAN; 2];
    // SAFETY: an empty input with a null pointer is read as no bytes.
    unsafe { exported::bench_measure(5, core::ptr::null(), 0, 1, empty.as_mut_ptr()) };
    assert_eq!(empty, [5.0, 1.0]);
}
