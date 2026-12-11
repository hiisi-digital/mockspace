//! The one rule of modes, for every writer of a file's bits.

/// The permission bits of a file written as plain or as executable, from the bits it stands with.
/// Executable adds the bit to each class that can read; plain clears it on every class. The other
/// bits stay as they were.
pub(crate) const fn with_exec_bit(mode: u32, exec: bool) -> u32 {
    if exec { mode | ((mode & 0o444) >> 2) } else { mode & !0o111 }
}

/// The mode an entry of an edit asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// A plain file, as `put` asks.
    Plain,
    /// An executable file, as `put_exec` asks.
    Executable,
    /// The mode the file has on the state written on, as a replace asks; plain for a new file.
    Kept,
}

impl Asked {
    /// The permission bits of a file written with this mode, from the bits it stands with: the one
    /// rule for the first two, the bits as they are for the third.
    pub(crate) const fn bits(self, held: u32) -> u32 {
        match self {
            Self::Plain => with_exec_bit(held, false),
            Self::Executable => with_exec_bit(held, true),
            Self::Kept => held,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, with_exec_bit};

    // Mutation: apply the rule to the third mode, or keep the bits for the first two.
    #[test]
    fn each_mode_asked_gives_the_bits_it_says() {
        assert_eq!(Asked::Plain.bits(0o755), 0o644);
        assert_eq!(Asked::Executable.bits(0o644), 0o755);
        assert_eq!(
            Asked::Kept.bits(0o755),
            0o755,
            "the third keeps an executable file"
        );
        assert_eq!(Asked::Kept.bits(0o640), 0o640, "and a plain one");
    }

    // Mutation: add the bit to every class, or to the owner alone.
    #[test]
    fn executable_adds_the_bit_to_each_class_that_can_read() {
        assert_eq!(with_exec_bit(0o644, true), 0o755);
        assert_eq!(with_exec_bit(0o640, true), 0o750);
        assert_eq!(with_exec_bit(0o600, true), 0o700);
        assert_eq!(
            with_exec_bit(0o604, true),
            0o705,
            "a class that cannot read is left alone"
        );
        assert_eq!(
            with_exec_bit(0o200, true),
            0o200,
            "no class that can read, no bit added"
        );
        assert_eq!(
            with_exec_bit(0o755, true),
            0o755,
            "executable again changes nothing"
        );
    }

    // Mutation: clear the bit on the owner alone, or clear every other bit as well.
    #[test]
    fn plain_clears_the_bit_on_every_class_and_keeps_the_rest() {
        assert_eq!(with_exec_bit(0o755, false), 0o644);
        assert_eq!(with_exec_bit(0o750, false), 0o640);
        assert_eq!(with_exec_bit(0o111, false), 0o000);
        assert_eq!(
            with_exec_bit(0o4755, false),
            0o4644,
            "bits above the classes stay"
        );
        assert_eq!(
            with_exec_bit(0o644, false),
            0o644,
            "plain again changes nothing"
        );
    }
}
