//! A scratch left asked taken: the node of the machine a carried
//! session landed on asks the machine it left to take the scratch
//! its carry left there, and hands it the session's arrival file,
//! which says what was laid where it landed.

use std::io;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{FromCounted, SettleAsked};

/// A scratch left asked taken, of the machine a session left
/// ([`crate::wire::Request::SettleLanded`]): whose scratch, the
/// arrival file the machine it landed on holds of it, and which
/// machine asks. No session and no client asks it: the node of the
/// machine landed on asks by itself, over its link, and the end of
/// that link says the machine as `from`, so an ask that says none,
/// or one that is no text, is refused whole and never read as a
/// client's. What is answered is the asked node's own reading of
/// its own carries and of where it sees the session; the arrival
/// is a claim, which that machine's harness holds against the done
/// file its own carry wrote; the node reads in it only that it
/// says `whole`. An ask that says a key this build doesn't know
/// is refused whole: one from later could narrow what is to be
/// taken, and passing it by would take more than was asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettleLanded {
    /// The session whose carry left the scratch.
    pub session: String,
    /// The session's arrival file, as the machine it landed on
    /// wrote it: an object of at most [`Self::ARRIVAL_MOST`] bytes
    /// written, kept as it was said. One past that is refused
    /// whole, by the node that asks, by each end of the link and by
    /// the node asked.
    #[serde(deserialize_with = "crate::wire::words::object")]
    pub arrival: Map<String, Value>,
    /// The machine that asks, as the end of its link with this one
    /// says.
    pub from: String,
    /// What that machine's node counted, outside every fence, of
    /// the scratch laid there ([`FromCounted`]), or none: the node's
    /// own word, where the arrival is the session's. An end hands
    /// it only to a node of a build that reads it, and one left out
    /// proves nothing laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_counted: Option<FromCounted>,
}

impl SettleLanded {
    /// The most bytes an arrival handed with the ask may be, as it
    /// is written: far more than a harness writes of one.
    pub const ARRIVAL_MOST: usize = 256 * 1024;

    /// Whether `arrival`, as it is written, is no more than
    /// [`Self::ARRIVAL_MOST`] bytes. It is counted as it is
    /// written and held nowhere, so one of any size costs its
    /// reader no more than the count.
    #[must_use]
    pub fn arrival_within(arrival: &Map<String, Value>) -> bool {
        let mut counted = Counted(0);
        serde_json::to_writer(&mut counted, arrival).is_ok()
    }

    /// Whether an ask of `session` with `arrival` names a session
    /// within its bound ([`SettleAsked::named_within`]) and hands an
    /// arrival within its own.
    #[must_use]
    pub fn said_within(session: &str, arrival: &Map<String, Value>) -> bool {
        SettleAsked::named_within(session, None) && Self::arrival_within(arrival)
    }
}

/// How many bytes were written, refusing the one that would pass
/// [`SettleLanded::ARRIVAL_MOST`].
struct Counted(usize);

impl io::Write for Counted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len();
        if self.0 > SettleLanded::ARRIVAL_MOST {
            return Err(io::Error::other("past the most an arrival may be"));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
