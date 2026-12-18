//! How lines fared on a link, as its end on this machine says to
//! its node, and with it what that end heard the link's far machine
//! say its sessions are stuck on. And what such an end asks and
//! says of the lines whose sender a node proved, which its node
//! keeps in its memory alone ([`Proved`], [`TookProved`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// The most sessions one word says are stuck: as many as a link
/// holds a worker's own word of.
pub const STUCK_MOST: usize = 1024;

/// The longest id of a session one word says is stuck, in bytes: the
/// mesh's own are under 64.
pub const SESSION_MOST: usize = 96;

/// What a machine's node says each of its sessions is stuck on, by
/// the session's id: each word whole as that node said it, as a
/// link's presence bears it, a key this build knows nothing of
/// among them.
pub type Stuck = BTreeMap<String, Value>;

/// How lines fared on a link with `machine`, as its end on this
/// machine says to its node ([`super::Request::Fared`]). An end with nothing
/// to say of any line still says so, naming none, so its node knows
/// the link stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fared {
    /// The link's far end.
    pub machine: String,
    /// Each line's id, and how it fared.
    pub lines: Vec<(String, Fare)>,
    /// When the end made this word, by the wall clock in
    /// milliseconds, which it writes its mark that it stands apart
    /// by too: a word that a line was held back counts as said
    /// then, so one made before a mark and taken after it counts
    /// as from before. An end from before this says none, and its
    /// word counts from when its node takes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<i64>,
    /// What the end heard `machine` say each session is stuck on,
    /// all of it: it takes the place of all that end said before, so
    /// a session it names no more is stuck no more, and one that
    /// names none says none is. Left out, the end says nothing of
    /// them, which is how an end from before this is read: what it
    /// said last stands until its node lets it go, two minutes after
    /// it was said. It is whole or not said: one that is no object,
    /// that names more than [`STUCK_MOST`] sessions, or that holds
    /// an id of more than [`SESSION_MOST`] bytes or one that could
    /// be no session's, or a word that is no object or is of more
    /// than [`crate::store::stuck::MOST`] bytes, reads as left out,
    /// since a part would say the rest are not stuck. The lines
    /// beside it are read all the same.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "stuck_read"
    )]
    pub stuck: Option<Stuck>,
}

/// `said` where it is within what one word may say of the sessions
/// stuck ([`Fared::stuck`]), and none where it is past any of it.
#[must_use]
pub fn stuck_within(said: Stuck) -> Option<Stuck> {
    let fits = |(session, word): (&String, &Value)| {
        session.len() <= SESSION_MOST
            && crate::store::folders::safe(session).is_ok()
            && word.is_object()
            && word.to_string().len() <= crate::store::stuck::MOST
    };
    (said.len() <= STUCK_MOST && said.iter().all(fits)).then_some(said)
}

/// Reads what a word says of the sessions stuck, whatever its shape:
/// an object within its bounds, and anything else as not said.
fn stuck_read<'de, D: Deserializer<'de>>(said: D) -> Result<Option<Stuck>, D::Error> {
    let Value::Object(said) = crate::heard::word(said)? else {
        return Ok(None);
    };
    if said.len() > STUCK_MOST {
        return Ok(None);
    }
    Ok(stuck_within(said.into_iter().collect()))
}

/// The most lines one ask names of those a node keeps as proved,
/// or one word of those an end took so: an end names the one it
/// sends or hears, so this is far past any it says.
pub const PROVED_MOST: usize = 256;

/// Which of these lines a node keeps as proved
/// ([`super::Request::Proved`]): each by the id its file is read
/// by and the 64 hex of the words it says
/// ([`crate::store::leaves::said_in`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proved {
    /// Each line's id and the 64 hex of its words.
    pub lines: Vec<(String, String)>,
}

/// The lines the end of this machine's link with `machine` took as
/// proved from the node at its other end, as it says to its own
/// node before it keeps one ([`super::Request::TookProved`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TookProved {
    /// The link's far end.
    pub machine: String,
    /// Each line's id and the 64 hex of its words.
    pub lines: Vec<(String, String)>,
}

/// How a line fared on a link, as that link's end judged it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fare {
    /// The end sent it to its far end.
    Sent,
    /// Its far end holds it already, as one that came from there
    /// does, or one that is its by another way.
    There,
    /// The end held it back, as one its far end can't use: it is not
    /// delivered there, and is judged by what else the node knows.
    Held,
}
