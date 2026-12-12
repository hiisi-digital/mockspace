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
//! Every constructor is a `const fn` that refuses what the harness would
//! refuse, so a declaration written as a `const` or a `static` with a malformed
//! name or unit, a name twice, one of the harness's own names or no measure at
//! all does not build, and neither does a report function returning another
//! count of values than its list declares. `tests/compile_fail/` holds one case
//! of each, with the compiler's words.

mod ffi;
mod vocab;

#[cfg(test)]
mod tests;

pub use ffi::{MeasureFn, MeasureList, MeasuresFn, values};
use vocab::vocabulary;

/// The longest name a measure may carry.
pub const NAME_MAX: usize = 48;
/// The longest unit symbol a measure may carry.
pub const UNIT_MAX: usize = 16;

vocabulary! {
    /// What a measured value depends on, which decides where its samples pool.
    pub enum Depends {
        /// The machine that measured it: compared within one machine class only.
        Machine = 0 => "machine",
        /// The seed alone: the same on every machine, so runs on several
        /// machines pool their seeds. The harness checks it by measuring a seed
        /// twice.
        Seed = 1 => "seed",
    }
}

vocabulary! {
    /// Which way a value of the measure is better.
    pub enum Better {
        /// Smaller is better: time, error, memory.
        Lower = 0 => "lower",
        /// Larger is better: recall, throughput.
        Higher = 1 => "higher",
        /// Neither: a quantity recorded to be read, not ranked.
        Neither = 2 => "neither",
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

    /// The text as a string.
    ///
    /// # Safety
    ///
    /// `self` points at `len` readable bytes of UTF-8 for as long as the result
    /// lives: it was made by [`Text::of`], or read from a dylib that stays
    /// loaded and checked to hold such bytes.
    const unsafe fn as_str<'a>(self) -> &'a str {
        // SAFETY: the caller's contract.
        unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.ptr, self.len)) }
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
        unsafe { self.name.as_str() }
    }

    /// The unit symbol.
    #[must_use]
    pub const fn unit(&self) -> &'static str {
        // SAFETY: as for `name`.
        unsafe { self.unit.0.as_str() }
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
    /// `raw` was handed over by an arm's `bench_measures` export and its two
    /// texts point at memory that stays readable while the dylib stays loaded.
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
