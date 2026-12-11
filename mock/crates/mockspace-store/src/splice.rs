//! A splice: the ranges replaced in one file, and the whole bytes they were computed from.

use core::fmt;

/// A half-open span of byte offsets, `start .. end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end:   usize,
}

impl Span {
    const fn is_insert(self) -> bool {
        self.start == self.end
    }
}

/// Why a range cannot be added to a splice. Each names the range that was refused and, where one
/// conflicts, the range already in the splice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpliceError {
    /// The range starts after it ends.
    Reversed {
        range: Span,
    },
    /// The range ends past the end of the bytes.
    PastTheEnd {
        range: Span,
        len:   usize,
    },
    /// Two ranges that are not inserts overlap, or are the same span. Ranges that only touch are
    /// no conflict.
    Overlaps {
        range: Span,
        with:  Span,
    },
    /// Two inserts at one position, which would land in the order they were given.
    TwoInsertsAt {
        at: usize,
    },
    /// An insert strictly inside a range, which replaces what it would land in.
    InsertInside {
        at:    usize,
        range: Span,
    },
}

impl fmt::Display for SpliceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let span = |s: &Span| format!("{} .. {}", s.start, s.end);
        match self {
            Self::Reversed {
                range,
            } => write!(f, "the range {} starts after it ends", span(range)),
            Self::PastTheEnd {
                range,
                len,
            } => write!(f, "the range {} ends past the {len} bytes", span(range)),
            Self::Overlaps {
                range,
                with,
            } => {
                write!(
                    f,
                    "the range {} overlaps the range {}",
                    span(range),
                    span(with)
                )
            },
            Self::TwoInsertsAt {
                at,
            } => {
                write!(
                    f,
                    "two inserts at {at}, which would land in the order they were given"
                )
            },
            Self::InsertInside {
                at,
                range,
            } => write!(f, "an insert at {at} lies inside the range {}", span(range)),
        }
    }
}

impl std::error::Error for SpliceError {}

/// One range: a span and the bytes that replace it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Range {
    span: Span,
    with: Vec<u8>,
}

/// How two ranges that are not the same one conflict, if they do.
fn conflict(new: Span, old: Span) -> Option<SpliceError> {
    match (new.is_insert(), old.is_insert()) {
        (true, true) if new.start == old.start => {
            Some(SpliceError::TwoInsertsAt {
                at: new.start,
            })
        },
        (true, false) if old.start < new.start && new.start < old.end => {
            Some(SpliceError::InsertInside {
                at:    new.start,
                range: old,
            })
        },
        (false, true) if new.start < old.start && old.start < new.end => {
            Some(SpliceError::InsertInside {
                at:    old.start,
                range: new,
            })
        },
        (false, false) if new.start < old.end && old.start < new.end => {
            Some(SpliceError::Overlaps {
                range: new,
                with:  old,
            })
        },
        _ => None,
    }
}

/// The ranges replaced in one file, and the whole bytes they were computed from. The edit takes it
/// by value as a replace of the whole file, guarded by those bytes, so no range reaches an edit
/// apart from the bytes it was computed from.
///
/// A splice that exists holds only ranges in bounds, sorted and not in conflict, so the bytes it
/// gives cannot fail to be made. Ranges that touch are allowed. Ranges that overlap, or are the
/// same span, are refused, and so are two inserts at one position. An insert at the start or at the
/// end of a range lands before or after that range's replacement, and one strictly inside it is
/// refused. The order the ranges are given in does not matter: the bytes are a function of the
/// base and the set of ranges.
///
/// A splice knows bytes and nothing of text: a caller that cuts text keeps to character boundaries.
///
/// Its fields are private and every way to make one takes the bytes its ranges are computed from,
/// so a struct literal outside the crate does not compile:
///
/// ```compile_fail,E0451
/// # // a_splice_cannot_be_built_by_a_literal
/// let splice = mockspace_store::Splice {
///     path:   String::from("a"),
///     base:   Vec::new(),
///     ranges: Vec::new(),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Splice {
    path:   String,
    base:   Vec<u8>,
    ranges: Vec<Range>,
}

impl Splice {
    /// A splice of the file at `path`, whose bytes are `base`, with no range yet.
    pub fn new(path: impl Into<String>, base: impl Into<Vec<u8>>) -> Self {
        Self {
            path:   path.into(),
            base:   base.into(),
            ranges: Vec::new(),
        }
    }

    /// Replace the bytes `start .. end` by `with`. An insert has `start == end`, and a delete an
    /// empty `with`.
    pub fn replace(
        mut self,
        start: usize,
        end: usize,
        with: impl Into<Vec<u8>>,
    ) -> Result<Self, SpliceError> {
        let span = Span {
            start,
            end,
        };
        if start > end {
            return Err(SpliceError::Reversed {
                range: span,
            });
        }
        if end > self.base.len() {
            return Err(SpliceError::PastTheEnd {
                range: span,
                len:   self.base.len(),
            });
        }
        // the ranges are in order of (start, end), so the ends are in order too, and only those
        // next to where this one goes can conflict with it
        let key = |s: Span| (s.start, s.end);
        let at = self.ranges.partition_point(|r| key(r.span) < key(span));
        for old in self.ranges[.. at].iter().rev() {
            if old.span.end < span.start {
                break;
            }
            if let Some(e) = conflict(span, old.span) {
                return Err(e);
            }
        }
        for old in &self.ranges[at ..] {
            if old.span.start > span.end {
                break;
            }
            if let Some(e) = conflict(span, old.span) {
                return Err(e);
            }
        }
        self.ranges.insert(at, Range {
            span,
            with: with.into(),
        });
        Ok(self)
    }

    /// Insert `with` at the offset `at`.
    pub fn insert(self, at: usize, with: impl Into<Vec<u8>>) -> Result<Self, SpliceError> {
        self.replace(at, at, with)
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    /// The bytes the ranges were computed from.
    pub fn base(&self) -> &[u8] {
        &self.base
    }

    /// Whether the splice holds no range.
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// The base with every range replaced.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.base.len());
        let mut from = 0;
        for range in &self.ranges {
            out.extend_from_slice(&self.base[from .. range.span.start]);
            out.extend_from_slice(&range.with);
            from = range.span.end;
        }
        out.extend_from_slice(&self.base[from ..]);
        out
    }

    /// The path, the bytes the ranges were computed from, and the bytes they give.
    pub(crate) fn into_parts(self) -> (String, Vec<u8>, Vec<u8>) {
        let bytes = self.bytes();
        (self.path, self.base, bytes)
    }
}

#[cfg(test)]
#[path = "splice_tests.rs"]
mod tests;
