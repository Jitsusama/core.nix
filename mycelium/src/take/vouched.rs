//! How a take is one passed on, as the end of the link that handed
//! it knew.
//!
//! A node holds every take told as passed on alike, by the stay
//! mark, a trial and the revision it runs ([`super::here_as_passed`]),
//! and keeps apart whether a machine vouched for the build
//! ([`super::stood`]), which is what a machine says of it when asked how
//! its take went.

/// Which kind of take passed on one is: each is held alike, and
/// they are kept apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passed {
    /// The end held the asker as a machine beside this one and
    /// heard it say its node proved the build and passes it on.
    Vouched,
    /// Nobody said a node proved the build: the take only names
    /// this machine among its machines.
    ByName,
    /// Whether a machine vouched for the build can't be said: whoever
    /// said its node proved it was held as none beside this one, as
    /// one heard ahead of its facts is, or the end is older than the
    /// word and says nothing of it.
    Unknown,
}

impl Passed {
    /// Which it is, by what the end said of whether a machine
    /// `vouched` for the build: that one did, that none did, or
    /// nothing.
    #[must_use]
    pub const fn of(vouched: Option<bool>) -> Self {
        match vouched {
            Some(true) => Self::Vouched,
            Some(false) => Self::ByName,
            None => Self::Unknown,
        }
    }

    /// Which it is, as an end heard the take: whether it holds the
    /// asker as a `worker_machine` beside its machine, and whether the asker
    /// said its node `proved` the build and passes it on.
    #[must_use]
    pub const fn heard(worker_machine: bool, proved: bool) -> Self {
        match (proved, worker_machine) {
            (true, true) => Self::Vouched,
            (true, false) => Self::Unknown,
            (false, _) => Self::ByName,
        }
    }

    /// Whether a machine vouched for the build, where that is known.
    #[must_use]
    pub const fn vouched(self) -> Option<bool> {
        match self {
            Self::Vouched => Some(true),
            Self::ByName => Some(false),
            Self::Unknown => None,
        }
    }
}
