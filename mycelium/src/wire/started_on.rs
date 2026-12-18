//! A hold on another machine that a cell started, as the node whose
//! book of starts names it says it, the bounds of an ask for such
//! holds, and how a frame of a link says them as they move.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A hold on another machine than the one that says it, which a
/// cell of the sayer's started as the sayer's node's book of starts
/// names it ([`crate::wire::Request::StartedOn`]): `{"machine":
/// NAME, "held": ID}`. An end of a link says such holds beside the
/// presence of the session that goes by the cell's address, so a
/// machine that hears the hold's own machine name that cell its
/// starter can tell the word from one nothing bears out. It grants
/// nothing: no end, read or count goes by it.
///
/// The ask, [`crate::wire::Request::StartedOn`], names the addresses
/// asked about: [`StartedOn::ASKED_MOST`] at most, each one an
/// address ([`StartedOn::asks_of`]), and an ask past either is
/// refused whole, never cut short. An end of a link asks it of its
/// machine's node at that node's own socket, as it asks
/// [`crate::wire::Request::StartedBy`]; it changes nothing. The
/// answer, [`crate::wire::Response::StartedOn`], says the holds by
/// the address as it was asked, newest first and
/// [`StartedOn::MOST`] an address at most: past those the older
/// are not said, and an address the book names no such hold for
/// is left out. A key an entry of the answer bears that this
/// build doesn't know is read past.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StartedOn {
    /// The machine the hold is on.
    pub machine: String,
    /// The id its holder there keeps it by.
    pub held: String,
}

impl StartedOn {
    /// The most holds said of one address, the newest started.
    pub const MOST: usize = 64;

    /// The most addresses one ask names.
    pub const ASKED_MOST: usize = 1024;

    /// Whether `said` is an address an ask may name: 1 to 255
    /// letters and digits, as every address the wire reads is
    /// judged.
    #[must_use]
    pub fn asks_of(said: &str) -> bool {
        super::marked::address(&Value::from(said)).is_some()
    }
}

/// What a frame of a link says of the holds a session's cell started
/// on other machines, as its end's node's book of starts names them,
/// newest first: the list as it now stands, said when it moved, or
/// none said, which leaves the one last said standing. An end older
/// than the word says none and passes one over.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct StartedOnSaid(pub Option<Vec<StartedOn>>);

impl StartedOnSaid {
    /// Whether it says none, so a frame leaves it out.
    #[must_use]
    pub const fn is_none(&self) -> bool {
        self.0.is_none()
    }
}

impl<'de> Deserialize<'de> for StartedOnSaid {
    /// Reads it so that a shape this build can't read costs the word
    /// and not the frame ([`crate::heard::word`]): anything but a
    /// list is none said, and anything in it but a machine and a
    /// held id is left out.
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let Value::Array(holds) = crate::heard::word(from)? else {
            return Ok(Self(None));
        };
        let read = |hold| serde_json::from_value(hold).ok();
        Ok(Self(Some(holds.into_iter().filter_map(read).collect())))
    }
}
