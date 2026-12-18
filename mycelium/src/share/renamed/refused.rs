//! The words that refuse a rename asked on this machine, each in one
//! line that opens on the machine's name, says why nothing is
//! renamed and ends on what works.

/// Why a rename is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Why<'a> {
    /// What was asked is no id under the older word.
    Unshaped,
    /// A machine made this one, `by` name.
    Made {
        /// The machine that made this one.
        by: &'a str,
    },
    /// Nothing is kept here under the id.
    Unkept,
    /// Something is kept here under the id it would be given too.
    Both,
    /// The hypha has ended here.
    Ended,
    /// Its record here waits for another machine's copy.
    Waits {
        /// The machine whose copy it waits for, where that is kept.
        on: Option<&'a str>,
    },
    /// A machine that shares it reads no id under the newer word.
    Older {
        /// That machine.
        sharer: &'a str,
    },
    /// No hello of a machine that shares it, read on a link here,
    /// says its end reads a rename.
    Unread {
        /// That machine.
        sharer: &'a str,
    },
    /// A session lives on it.
    Lived {
        /// The session, as the mesh names it.
        session: &'a str,
        /// The machine it lives on.
        on: &'a str,
        /// How many more live on the hypha.
        more: usize,
    },
    /// This account's configuration names it by the older id alone.
    Named {
        /// Where the configuration names it.
        place: &'a str,
    },
    /// The node gave no answer.
    Unanswered,
}

/// The line that refuses, on `machine`, to rename the hypha `was`,
/// as `why` says.
pub(super) fn refused(machine: &str, was: &str, why: Why<'_>) -> String {
    todo!("the line that refuses {was} on {machine}: {why:?}")
}
