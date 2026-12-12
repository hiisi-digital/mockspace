//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A fixed vocabulary of a measure's declaration, declared once: each value
//! with its code across the dylib boundary and the word the results write, and
//! every conversion generated from that one list.

/// Declare a vocabulary enum, `repr(u8)`, from one list of
/// `Variant = code => "word"` lines. Generates `ALL`, `word`, `from_word`,
/// `code` and `of_code`, so the four can never disagree.
macro_rules! vocabulary {
    (
        $(#[$m:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vm:meta])* $variant:ident = $code:literal => $word:literal, )+
        }
    ) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        $vis enum $name {
            $( $(#[$vm])* $variant = $code, )+
        }

        impl $name {
            /// Every value, in the order declared.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The word the results write for it.
            #[must_use]
            pub const fn word(self) -> &'static str {
                match self {
                    $( $name::$variant => $word, )+
                }
            }

            /// The value read back from its word, or `None` for any other word.
            #[must_use]
            pub fn from_word(word: &str) -> Option<Self> {
                $( if word == $word { return Some($name::$variant); } )+
                None
            }

            /// Its code across the dylib boundary.
            #[must_use]
            pub(crate) const fn code(self) -> u8 {
                self as u8
            }

            /// The value of a code read from a dylib, or `None` for any other.
            #[must_use]
            pub(crate) const fn of_code(code: u8) -> Option<Self> {
                $( if code == $code { return Some($name::$variant); } )+
                None
            }
        }
    };
}

pub(crate) use vocabulary;
