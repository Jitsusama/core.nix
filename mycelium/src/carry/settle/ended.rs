//! A stand-in for a carry whose hypha has ended at both ends of a
//! link, beside the cases that want it: it holds no scratch, lays no
//! mark and hurries no carry, so each case is red on it.

use crate::carry::kept::{Kept, State};
use crate::share::exchange::Places;

use super::{Settler, due};

/// The file of a node's state folder that keeps the carries it
/// ordered.
pub const CARRIES: &str = "carries.jsonl";

/// The file of a node's state folder that keeps what each settling
/// answered.
pub const SETTLES: &str = "settles.jsonl";

/// The folder of a node's state folder that keeps a mark for each
/// ended hypha whose scratch waits on a carry.
pub const MARKS: &str = "settles-ended";

/// How many marks may stand at once.
pub const MARKS_MOST: usize = 64;

/// Whether quest `quest`'s scratch on machine `here` stays at `now`
/// for a carry from here: never, as a stand-in.
#[must_use]
pub fn holds(_places: &Places, _quest: &str, _here: &str, _now: jiff::Timestamp) -> bool {
    false
}

impl Settler {
    /// Whether `carry`, standing as `state`, is settled now on machine
    /// `here`: as its day says alone, as a stand-in.
    #[must_use]
    pub fn due(&self, carry: &Kept, state: &State, here: &str, now: jiff::Timestamp) -> bool {
        due(carry, state, here, now)
    }
}
