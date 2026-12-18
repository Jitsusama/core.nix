//! When this machine's gifts last moved, and which of a link's
//! looks read the marks of who was given what.
//!
//! The end that made a worker names to it the machines given each
//! quest it serves, read from a folder of marks a machine. Reading
//! them on every look would walk every folder every second, so a
//! look reads them as the link opens, where it first says a quest,
//! and on every tenth look after. A gift is one more: each one that
//! gives a quest or takes one back holds this machine's gifts as
//! it does ([`Places::holds_gifts`]), in whichever process it runs,
//! and says when it let them go in the time of the file they are
//! held by. A look asks the disk for that one time and reads the
//! marks where it is another than the last look found, so a gift
//! is named on the first look after it, and gifts that come faster
//! than looks cost one reading a look.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Weak};
use std::time::SystemTime;

use super::super::moved::{Whole, writing};
use super::{Gifts, Places};

/// The file in this machine's state that its gifts are held by a
/// lock on, whose time says when they were last let go.
pub(super) const HELD_BY: &str = "given.lock";

/// How many looks pass between two at which machines were given each
/// quest an end shares to a machine it made, where no gift moved:
/// every folder of marks under `given` is looked into for each,
/// where a look is every second, so a set that changed by no gift
/// is said within these.
pub(super) const GIVEN_LOOKED_EVERY: u32 = 10;

/// Where an end stands among its looks at who was given what.
#[derive(Debug, Default)]
pub(super) struct Looks {
    /// How many looks it took since one that read the marks.
    taken: u32,
    /// When this machine's gifts last moved, as its last look found
    /// it: none where it found no time.
    moved: Option<SystemTime>,
    /// Whether the look now made was woken ahead of the link's pace
    /// ([`Self::woken`]).
    woken: bool,
    /// How many looks read the marks ([`Self::read`]).
    read: u64,
    /// The node's table of who was given what, as the last look
    /// that read the marks took it ([`Self::reads`]), for as long
    /// as the node remembers it: a link keeps none alive.
    whole: Weak<Whole>,
    /// Whether the log was told that a look had no such table.
    unmade: bool,
}

impl Looks {
    /// Which look since one that read the marks this one is, zero
    /// for one that reads them: one that first says a quest, as
    /// `anew` tells, one that finds the gifts moved at another time
    /// than the look before did, and every
    /// [`GIVEN_LOOKED_EVERY`] after. The time is read here, before
    /// the marks are, so a gift that ends while they are read is
    /// found by the next look. Another time and not a later one: a
    /// clock set back costs one reading and loses no gift. A look
    /// woken ahead of the link's pace that reads no mark is counted
    /// as none since: the pace counts a second a look, and woken
    /// looks counted too would have the marks read oftener.
    pub(super) fn next(&mut self, anew: bool, places: &Places) -> u32 {
        let moved = places.gifts_moved();
        let read = anew || moved != self.moved;
        let look = if read { 0 } else { self.taken };
        self.read += u64::from(look == 0);
        self.moved = moved;
        if look == 0 || !self.woken {
            self.taken = (look + 1) % GIVEN_LOOKED_EVERY;
        }
        look
    }

    /// How many looks [`Self::next`] named as reading the marks, so
    /// a look that asked it tells whether it was one, for the count
    /// of a link's looks ([`Places::looks_counted`]).
    pub(super) const fn read(&self) -> u64 {
        self.read
    }

    /// Notes `whole` as the table the look now made reads the
    /// marks from, and says whether it is this end's first look
    /// that had none: what the log is told once a link.
    pub(super) fn reads(&mut self, whole: Option<&Arc<Whole>>) -> bool {
        let first = whole.is_none() && !std::mem::replace(&mut self.unmade, true);
        self.whole = whole.map_or_else(Weak::new, Arc::downgrade);
        first
    }

    /// The table the look now made reads the marks from
    /// ([`Self::reads`]): none where it had none, or the node has
    /// forgotten it since, as it does where a gift moved while
    /// the table was made.
    pub(super) fn whole(&self) -> Option<Arc<Whole>> {
        self.whole.upgrade()
    }

    /// Keeps whether the look now made was `woken` ahead of the
    /// link's pace, for the count [`Self::next`] keeps.
    pub(super) fn woken(&mut self, woken: bool) {
        self.woken = woken;
    }

    /// Counts a look that rested, which read nothing: one that was
    /// to read the marks leaves that to the next look that looks.
    pub(super) fn rested(&mut self) {
        if self.taken != 0 {
            self.taken = (self.taken + 1) % GIVEN_LOOKED_EVERY;
        }
    }

    /// Whether the next look that looks reads the marks whatever
    /// it finds: the one that judges on what a look left to judge
    /// of who reaches what.
    pub(super) const fn reads_next(&self) -> bool {
        self.taken == 0
    }
}

impl Places {
    /// When this machine's gifts were last let go ([`Gifts::moved`]);
    /// none where they never were held or the time can't be read.
    /// A table of who was given what is kept by it
    /// ([`Self::given_whole`]).
    pub(super) fn gifts_moved(&self) -> Option<SystemTime> {
        let held_by = fs::metadata(self.state.join(HELD_BY)).ok()?;
        held_by.modified().ok()
    }
}

impl Gifts {
    /// The gifts of the state `state`, held by the lock on `lock`
    /// from now until this drops: no look of this process is
    /// answered of a mark of that state from memory meanwhile
    /// ([`writing`]), since what their holder writes it may ask of
    /// at once, before any watch has told of it.
    pub(super) fn held(lock: fs::File, state: &Path) -> Self {
        Self(lock, writing(state))
    }

    /// Says that the gifts moved now, to every look that reads when
    /// they last did ([`Looks::next`]): said while they are held
    /// still, so two that hold them one after the other say two
    /// times in their order. A time that can't be set leaves the
    /// gift to the tenth look. Said once, as they are let go, and
    /// with it every look of this process forgets what it
    /// remembers of the marks.
    pub(super) fn moved(&self) {
        let _ = self.0.set_modified(SystemTime::now());
        self.1.written();
    }
}
