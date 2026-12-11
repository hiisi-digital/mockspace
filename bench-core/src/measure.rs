//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Measures: the named quantities a bench records of an arm.
//!
//! Time is one measure among them. A [`Measure`] is a name, a [`Unit`], what
//! the value [`Depends`] on and which way is [`Better`]; the harness's own
//! readings, [`TIME`], [`INSTRUCTIONS`] and [`CYCLES`], are instances of it,
//! and an arm declares its own beside or instead of them, one value per seed.
//!
//! A quantity that depends only on the seed (an error against a reference, a
//! count, a settle time in simulated seconds) is the same on every machine, so
//! runs on several machines add seeds to one pool. One that depends on the
//! machine (time, peak memory) is compared within one machine class only.
//!
//! Every constructor is a `const fn` that refuses a malformed name or unit, so
//! a declaration written as a `const` or a `static` that the harness would
//! refuse does not build:
//!
//! ```compile_fail,E0080
//! use mockspace_bench_core::measure::{Better, Depends, Measure, Unit};
//! const BAD: Measure = Measure::new("Settle Time", Unit::SECONDS, Depends::Seed, Better::Lower);
//! ```
//!
//! ```compile_fail,E0080
//! use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};
//! const A: Measure = Measure::new("error", Unit::RATIO, Depends::Seed, Better::Lower);
//! static TWICE: Measures<2> = Measures::new([A, A]);
//! ```
//!
//! ```compile_fail,E0080
//! use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};
//! const T: Measure = Measure::new("time", Unit::NANOSECONDS, Depends::Machine, Better::Lower);
//! static TAKEN: Measures<1> = Measures::new([T]);
//! ```
//!
//! An arm exports its measures with [`export_measures!`](crate::export_measures),
//! whose report function returns exactly as many values as the list declares,
//! or does not build:
//!
//! ```compile_fail,E0308
//! use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};
//! const ERR: Measure = Measure::new("error", Unit::RATIO, Depends::Seed, Better::Lower);
//! static MEASURES: Measures<1> = Measures::new([ERR]);
//! fn report(_seed: u64, _input: &[u8], _n: usize) -> [f64; 2] { [0.0, 0.0] }
//! mockspace_bench_core::export_measures!(MEASURES, report);
//! ```

/// The longest name a measure may carry.
pub const NAME_MAX: usize = 48;
/// The longest unit symbol a measure may carry.
pub const UNIT_MAX: usize = 16;

/// What a measured value depends on, which decides where its samples pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Depends {
    /// The machine that measured it: compared within one machine class only.
    Machine,
    /// The seed alone: the same on every machine, so runs on several machines
    /// pool their seeds. The harness checks it by measuring a seed twice.
    Seed,
}

impl Depends {
    /// The word the results write for it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Depends::Machine => "machine",
            Depends::Seed => "seed",
        }
    }

    /// The value read back from its word, or `None` for any other word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "machine" => Some(Depends::Machine),
            "seed" => Some(Depends::Seed),
            _ => None,
        }
    }

    const fn code(self) -> u8 {
        match self {
            Depends::Machine => 0,
            Depends::Seed => 1,
        }
    }

    const fn of_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Depends::Machine),
            1 => Some(Depends::Seed),
            _ => None,
        }
    }
}

/// Which way a value of the measure is better.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Better {
    /// Smaller is better: time, error, memory.
    Lower,
    /// Larger is better: recall, throughput.
    Higher,
    /// Neither: a quantity recorded to be read, not ranked.
    Neither,
}

impl Better {
    /// The word the results write for it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Better::Lower => "lower",
            Better::Higher => "higher",
            Better::Neither => "neither",
        }
    }

    /// The value read back from its word, or `None` for any other word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "lower" => Some(Better::Lower),
            "higher" => Some(Better::Higher),
            "neither" => Some(Better::Neither),
            _ => None,
        }
    }

    const fn code(self) -> u8 {
        match self {
            Better::Lower => 0,
            Better::Higher => 1,
            Better::Neither => 2,
        }
    }

    const fn of_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Better::Lower),
            1 => Some(Better::Higher),
            2 => Some(Better::Neither),
            _ => None,
        }
    }
}

/// A `'static` string as it crosses the dylib boundary: a pointer and a length.
#[repr(C)]
#[derive(Clone, Copy)]
struct Text {
    ptr: *const u8,
    len: usize,
}

// SAFETY: a `Text` is only ever made from a `&'static str`, immutable for the
// life of the program, so sharing it between threads shares nothing mutable.
unsafe impl Sync for Text {}
// SAFETY: as above.
unsafe impl Send for Text {}

impl Text {
    const fn of(s: &'static str) -> Self {
        Text {
            ptr: s.as_ptr(),
            len: s.len(),
        }
    }

    /// # Safety
    ///
    /// `self` points at `len` readable bytes for as long as the result lives.
    unsafe fn bytes<'a>(self) -> &'a [u8] {
        // SAFETY: the caller's contract.
        unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
    }
}

/// Whether `s` can name a measure: lowercase ASCII letters, digits and `_`,
/// starting with a letter, at most [`NAME_MAX`] bytes. A name is one column
/// value of the results files and one word of a report, so it carries no
/// delimiter, space or case to fold.
#[must_use]
pub const fn is_name(s: &[u8]) -> bool {
    if s.is_empty() || s.len() > NAME_MAX || !s[0].is_ascii_lowercase() {
        return false;
    }
    let mut i = 0;
    while i < s.len() {
        let b = s[i];
        if !(b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `s` can be a unit symbol: printable ASCII with no space, comma,
/// tab, quote or backslash, at most [`UNIT_MAX`] bytes (`ns`, `s`, `B`,
/// `count`, `1`, `sim_s`, `%`, `px/frame`).
#[must_use]
pub const fn is_unit(s: &[u8]) -> bool {
    if s.is_empty() || s.len() > UNIT_MAX {
        return false;
    }
    let mut i = 0;
    while i < s.len() {
        let b = s[i];
        if !(b.is_ascii_graphic() && b != b',' && b != b'"' && b != b'\\') {
            return false;
        }
        i += 1;
    }
    true
}

/// The unit a measure's values are in, as the symbol the results write.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unit(Text);

impl Unit {
    /// Nanoseconds, the unit of the harness's own time.
    pub const NANOSECONDS: Unit = Unit::new("ns");
    /// Seconds.
    pub const SECONDS: Unit = Unit::new("s");
    /// Bytes.
    pub const BYTES: Unit = Unit::new("B");
    /// A count of things.
    pub const COUNT: Unit = Unit::new("count");
    /// A dimensionless ratio or fraction.
    pub const RATIO: Unit = Unit::new("1");

    /// A unit of the given symbol. Refuses, at compile time in a `const`, a
    /// symbol [`is_unit`] refuses.
    #[must_use]
    pub const fn new(symbol: &'static str) -> Self {
        assert!(
            is_unit(symbol.as_bytes()),
            "a unit is 1 to 16 printable ASCII bytes with no space, comma, quote or backslash"
        );
        Unit(Text::of(symbol))
    }
}

/// One named quantity the harness records of an arm, per seed.
///
/// The layout is `repr(C)` because an arm's list of them crosses the dylib
/// boundary; its fields are private, so the only way to make one is
/// [`Measure::new`], which checks it, and the harness checks again what it
/// reads from a dylib with [`Measure::read`].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Measure {
    name:    Text,
    unit:    Unit,
    depends: u8,
    better:  u8,
}

impl Measure {
    /// A measure. Refuses, at compile time in a `const`, a name [`is_name`]
    /// refuses.
    #[must_use]
    pub const fn new(name: &'static str, unit: Unit, depends: Depends, better: Better) -> Self {
        assert!(
            is_name(name.as_bytes()),
            "a measure's name is 1 to 48 bytes of lowercase ASCII letters, digits and `_`, \
             starting with a letter"
        );
        Measure {
            name: Text::of(name),
            unit,
            depends: depends.code(),
            better: better.code(),
        }
    }

    /// The name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        // SAFETY: a `Measure` made by `new` holds a `&'static str`'s pointer and
        // length; one read from a dylib is only ever handed out by `read`, after
        // its bytes were checked to be a name.
        unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.name.ptr, self.name.len)) }
    }

    /// The unit symbol.
    #[must_use]
    pub const fn unit(&self) -> &'static str {
        // SAFETY: as for `name`.
        unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.unit.0.ptr, self.unit.0.len)) }
    }

    /// What its values depend on.
    #[must_use]
    pub const fn depends(&self) -> Depends {
        match Depends::of_code(self.depends) {
            Some(d) => d,
            None => panic!("a checked measure holds a known dependence"),
        }
    }

    /// Which way is better.
    #[must_use]
    pub const fn better(&self) -> Better {
        match Better::of_code(self.better) {
            Some(b) => b,
            None => panic!("a checked measure holds a known direction"),
        }
    }

    /// The measure a dylib handed over, checked as [`Measure::new`] checks one:
    /// a name and a unit of the allowed bytes and a known dependence and
    /// direction. `None` for anything else.
    ///
    /// # Safety
    ///
    /// `raw` was written by an arm's `bench_measures` export and its two texts
    /// point at memory that stays readable while the dylib stays loaded.
    #[must_use]
    pub unsafe fn read(raw: &Measure) -> Option<Measure> {
        // SAFETY: the caller's contract.
        let (name, unit) = unsafe { (raw.name.bytes(), raw.unit.0.bytes()) };
        (is_name(name)
            && is_unit(unit)
            && Depends::of_code(raw.depends).is_some()
            && Better::of_code(raw.better).is_some())
        .then_some(*raw)
    }
}

impl core::fmt::Debug for Measure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Measure")
            .field("name", &self.name())
            .field("unit", &self.unit())
            .field("depends", &self.depends())
            .field("better", &self.better())
            .finish()
    }
}

/// The time of one call of the arm's run block, which the harness reads itself.
pub const TIME: Measure = Measure::new("time", Unit::NANOSECONDS, Depends::Machine, Better::Lower);
/// Instructions retired per call, read from the hardware counters where they
/// are armed.
pub const INSTRUCTIONS: Measure =
    Measure::new("instructions", Unit::COUNT, Depends::Machine, Better::Lower);
/// Cycles per call, read from the hardware counters where they are armed.
pub const CYCLES: Measure = Measure::new("cycles", Unit::COUNT, Depends::Machine, Better::Lower);

/// The measures the harness reads itself, whose names no arm may declare.
pub const BUILTIN: [Measure; 3] = [TIME, INSTRUCTIONS, CYCLES];

const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The measures one arm declares: at least one, every name its own and none a
/// name of [`BUILTIN`]. Made only by [`Measures::new`], which refuses the rest
/// at compile time in a `const` or a `static`.
#[derive(Clone, Copy, Debug)]
pub struct Measures<const K: usize>([Measure; K]);

impl<const K: usize> Measures<K> {
    /// The list, checked.
    #[must_use]
    pub const fn new(list: [Measure; K]) -> Self {
        assert!(K > 0, "an arm that declares measures declares at least one");
        let mut i = 0;
        while i < K {
            let name = list[i].name().as_bytes();
            let mut b = 0;
            while b < BUILTIN.len() {
                assert!(
                    !same(name, BUILTIN[b].name().as_bytes()),
                    "`time`, `instructions` and `cycles` are the harness's own measures"
                );
                b += 1;
            }
            let mut j = i + 1;
            while j < K {
                assert!(
                    !same(name, list[j].name().as_bytes()),
                    "an arm declares each measure once"
                );
                j += 1;
            }
            i += 1;
        }
        Measures(list)
    }

    /// The measures, in the order the report function's values come in.
    #[must_use]
    pub const fn as_slice(&self) -> &[Measure] {
        &self.0
    }
}

/// Ties a report function's values to the list it reports: one value per
/// declared measure, in its order, as the types say. Used by
/// [`export_measures!`](crate::export_measures).
#[inline(always)]
#[must_use]
pub const fn values<const K: usize>(_measures: &Measures<K>, values: [f64; K]) -> [f64; K] {
    values
}

/// What an arm exports so the harness reads its measures: the list.
pub type MeasuresFn = extern "C" fn(len: *mut usize) -> *const Measure;

/// What an arm exports so the harness reads its measures: one value per
/// declared measure for one seed, written to `values`. `input` and `input_len`
/// are the bytes the bench's routine built from `seed`, and `n` the point.
pub type MeasureFn = unsafe extern "C" fn(
    seed: u64,
    input: *const u8,
    input_len: usize,
    n: usize,
    values: *mut f64,
);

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
        pub extern "C" fn bench_measures(len: *mut usize) -> *const $crate::measure::Measure {
            let list = $list.as_slice();
            // SAFETY: the harness hands a pointer to one writable `usize`.
            unsafe { *len = list.len() };
            list.as_ptr()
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
            // SAFETY: the caller's contract.
            let input = if input_len == 0 {
                &[][..]
            } else {
                unsafe { ::core::slice::from_raw_parts(input, input_len) }
            };
            let out = $crate::measure::values(&$list, $report(seed, input, n));
            // SAFETY: the caller's contract: room for one value per measure.
            unsafe { ::core::ptr::copy_nonoverlapping(out.as_ptr(), values, out.len()) };
        }
    };
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn a_word_reads_back_as_its_value() {
        for d in [Depends::Machine, Depends::Seed] {
            assert_eq!(Depends::from_word(d.word()), Some(d));
        }
        for b in [Better::Lower, Better::Higher, Better::Neither] {
            assert_eq!(Better::from_word(b.word()), Some(b));
        }
        assert_eq!(Depends::from_word("Seed"), None);
        assert_eq!(Better::from_word("up"), None);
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
            assert!(unsafe { Measure::read(&m) }.is_none(), "a bad {what} is refused");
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

    /// The two exports carry the list and the values through the dylib's
    /// calling convention exactly as the harness calls them.
    #[test]
    fn the_exports_hand_over_the_list_and_one_value_per_measure() {
        let mut len = 0usize;
        let ptr = exported::bench_measures(&mut len);
        assert_eq!(len, 2);
        // SAFETY: `bench_measures` returned the static list's pointer and length.
        let list = unsafe { core::slice::from_raw_parts(ptr, len) };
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
}
