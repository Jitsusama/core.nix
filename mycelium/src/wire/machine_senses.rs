//! What a machine asks to be told of what its cells sense.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::declared::Kind;

/// What the machine `machine`, one this node made or holds as a
/// worker, wants told of `source`: the units its own cells sense
/// there, said whole in place of all it said of that source
/// before, answered [`super::Response::MachineSensed`] with what moved of
/// them after the count `after`, at once or once something does.
/// Only the end of the link to that machine is to ask it, naming
/// `machine` as its way in pinned it: the request proves nothing
/// of who asks, so a node is to take it only from a process it
/// reads as a link's end. `ask` and `opened` tell a later ask of
/// one machine and source from an earlier one, whichever reaches
/// the node first: the later came over the link that opened later,
/// or over one link bears the greater number. That holds of the
/// asks a node holds at once and no further, so a node is to
/// keep neither word past the ask that said it: a clock set back
/// makes a later link read as the earlier, and two links that
/// opened within a millisecond, as an end built before the
/// words, say nothing that tells their asks apart. It is written
/// in its older words, which every node reads, and read in either.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineSenses {
    /// The machine, as its link's way in names it.
    #[serde(rename = "room", alias = "machine")]
    pub machine: String,
    /// The source, as a unit opens with it.
    pub source: String,
    /// The units its cells sense of that source.
    pub units: Vec<String>,
    /// The count the machine has read up to, or none for all.
    #[serde(default)]
    pub after: u64,
    /// The number the machine's end gave the ask, which an end that
    /// asks is to count upward over one link; nought from an end
    /// built before the word.
    #[serde(default)]
    pub ask: u64,
    /// When the link the ask came over opened, in milliseconds of
    /// the wall clock of the machine whose node is asked: a
    /// link's numbers start over as it opens again, so this
    /// tells one link's asks from the next's, unless that clock
    /// was set back between the two or both opened within a
    /// millisecond. It is the asked node's own machine's clock,
    /// so one ahead of that clock is no link's. Nought from an
    /// end built before the word.
    #[serde(default)]
    pub opened: i64,
    /// The fence the cell that senses each unit runs in on the
    /// machine, by the unit as `units` says it: handed on only by the
    /// end of a link this node dialled by its own program to a machine
    /// a make of its booked under that very name. A unit none is said
    /// of, and every unit of an ask from any other end or one built
    /// before the word, is judged at the strictest.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fences: BTreeMap<String, Kind>,
}
