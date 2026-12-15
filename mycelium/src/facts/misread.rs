//! Which keys of a machine's record its node said and this build
//! read as none said, or without a part, told to the log by the
//! end of the machine's link. A stand-in: its cases come first, and
//! what they ask for is laid after them.

use std::time::Instant;

use super::Machine;

/// The machines the log was told of, and the keys of each that
/// wait for its next line.
pub(super) struct Told;

impl Told {
    /// A list that has told of no machine.
    pub(super) const fn none() -> Self {
        Self
    }

    /// The keys to name in a line of `machine` at `now`, `misread`
    /// among them, or none where no line is due.
    pub(super) fn tells(
        &mut self,
        _machine: &str,
        _misread: Vec<&'static str>,
        _now: Instant,
    ) -> Vec<&'static str> {
        todo!("one line of a machine in ten minutes, of 64 machines at once")
    }
}

/// Takes out of `record` the keys it was read without and tells
/// the log of them in one line of `machine`, read on `here`.
pub(crate) fn told(_machine: &str, _here: &str, _record: &mut Machine) {
    todo!("the keys taken out of the record, and one line that names them")
}
