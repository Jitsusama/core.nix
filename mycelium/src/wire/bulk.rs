//! A session's scratch parts sent by the bulk road, as a carry asks
//! its machine's node to send them and asks how each fared, and as
//! the node answers of the parts its own done file names; and the
//! word the landing end says to its machine's node once the last
//! of them landed.

use serde::{Deserialize, Serialize};

/// The session whose parts are sent and the machine they go to: what
/// both asks say ([`super::Request::BulkSend`],
/// [`super::Request::BulkFared`]), and, of a pass ahead, which pass.
/// Each of the three is a plain name of 1 to [`Self::NAME`] bytes,
/// of letters, digits, `-`, `_` and `.` that opens with a letter or
/// a digit, so none is a path; one that isn't is refused whole by
/// the node ([`Self::bounded`]), and a key this build doesn't know
/// is no ask, so no word an asker rests on is passed by: a node from
/// before a pass ahead reads no ask in one that says `pass`. Which
/// parts are sent is never the asker's to say: the node reads them
/// of the done file its own machine holds of the session, or, of a
/// pass, of the session's ahead file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BulkAsked {
    /// The quest the session works on, by its id.
    pub quest: String,
    /// The session, by its id.
    pub session: String,
    /// The machine its parts go to, by the name its link said.
    pub to: String,
    /// The pass ahead whose parts are meant, from 1 to
    /// [`Self::PASS`]: those the session's ahead file names, sent
    /// before any carry of the session is ordered. Left out of a
    /// carry's ask, which says no pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<u64>,
}

impl BulkAsked {
    /// The most bytes a quest's id, a session's id or a machine's
    /// name holds, as a line of a bulk stream holds them.
    pub const NAME: usize = crate::bulk::lines::NAME_MOST;

    /// The most a pass ahead is numbered.
    pub const PASS: u64 = crate::bulk::lines::PARTS_MOST;

    /// Whether the ask keeps its bounds: each of its three a plain
    /// name, and its pass, where it says one, a pass's number.
    #[must_use]
    pub fn bounded(&self) -> bool {
        [&self.quest, &self.session, &self.to]
            .into_iter()
            .all(|name| crate::bulk::lines::is_name(name))
            && self.pass.is_none_or(crate::bulk::ahead::numbers_a_pass)
    }
}

/// The session whose parts all landed and the machine they came
/// from: what the landing end of a bulk stream says to its own
/// machine's node ([`super::Request::BulkLanded`]), and nothing
/// else. Each of the three is a plain name as [`BulkAsked`]'s are,
/// refused whole where one isn't ([`Self::bounded`]), and a key
/// this build doesn't know is no word. Nobody who says it is
/// believed: it tells the node when to read the done file its
/// machine holds and the folder the parts lie in, and the node asks
/// that session's lay only where it reads every part whole itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BulkLanded {
    /// The quest the session works on, by its id.
    pub quest: String,
    /// The session, by its id.
    pub session: String,
    /// The machine its parts came from, by the name its handover
    /// is kept under.
    pub from: String,
}

impl BulkLanded {
    /// Whether the word keeps its bounds: each of its three a plain
    /// name.
    #[must_use]
    pub fn bounded(&self) -> bool {
        [&self.quest, &self.session, &self.from]
            .into_iter()
            .all(|name| crate::bulk::lines::is_name(name))
    }
}

/// How each part of a session fares ([`super::Response::BulkFared`]),
/// in the order its done file names them: what answers the ask to
/// send, once the send is taken, and the ask after how they fared. It
/// says [`Self::PARTS`] parts at the most, the most a done file
/// names, each by a file name of [`BulkPart::FILE`] bytes at the
/// most. A carry counts the parts a taken send says and holds every
/// later answer to that count.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkFared {
    /// One for each part.
    #[serde(default)]
    pub parts: Vec<BulkPart>,
}

impl BulkFared {
    /// The most parts a session's scratch crosses in.
    pub const PARTS: u64 = crate::bulk::lines::PARTS_MOST;
}

/// How one part fared. A later node may say a key more, which a
/// reader passes over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkPart {
    /// The part's file, a bare name: `<session>.scratch.<n>.tar`,
    /// or a pass ahead's `<session>.ahead.<pass>.<n>.tar`.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// How many of them the landing end last said it holds: nought
    /// for a part no stream has reached yet, as each part is of a
    /// session that waits behind another's to the same machine.
    pub sent: u64,
    /// The SHA-256 the landing end hashed from its own disk, in
    /// lower-case hex, once the part lies whole there. Left out
    /// until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landed: Option<String>,
    /// The words the part was given up in, the landing end's or the
    /// sending node's own, [`Self::REFUSED`] characters at the most.
    /// Left out of a part that wasn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

impl BulkPart {
    /// The most bytes a part's file name holds: a session's id,
    /// `.ahead.`, two numbers of four digits at the most with a dot
    /// between and `.tar`, the longer of a part's two names.
    pub const FILE: usize = BulkAsked::NAME + ".ahead.9999.9999.tar".len();
    /// The most characters a part's refusal holds.
    pub const REFUSED: usize = crate::bulk::refusals::MOST;
}

impl From<crate::bulk::sending::Fared> for BulkPart {
    fn from(fared: crate::bulk::sending::Fared) -> Self {
        Self {
            file: fared.file,
            bytes: fared.bytes,
            sent: fared.sent,
            landed: fared.landed,
            refused: fared.refused,
        }
    }
}

impl From<BulkPart> for crate::bulk::sending::Fared {
    fn from(part: BulkPart) -> Self {
        Self {
            file: part.file,
            bytes: part.bytes,
            sent: part.sent,
            landed: part.landed,
            refused: part.refused,
        }
    }
}
