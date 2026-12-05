//! A quest asked over a link (PROTOCOL.md, A Link): what this end
//! answers the other of the quests its node holds. Nothing is answered
//! yet: this is the shape its tests are written against.

use std::path::PathBuf;
use std::time::Duration;

use crate::share::exchange::Places;
use crate::wire::Reply;
#[cfg(test)]
use crate::wire::{Document, Kept, Request, Response};

/// How many quests a link answers at once.
pub(super) const AT_ONCE: usize = 2;

/// How many lines a link's asks for quests write to the log a minute.
const SAID_A_MINUTE: usize = 30;

/// How long a line said is remembered, so the same ask is said once.
const SAID_AGAIN: Duration = Duration::from_secs(60);

/// A quest the other end asked for.
pub(super) struct Asked {
    /// The quest's id, as the other end said it.
    pub(super) quest: String,
    /// The document's name, where one is asked for.
    pub(super) document: Option<String>,
    /// Who asked the other end's node, in its words, for the log alone.
    pub(super) by: String,
}

/// The two ends of the link an ask crossed: this machine and the one
/// that asked.
pub(super) struct Between {
    /// This machine.
    pub(super) here: String,
    /// The machine at the link's other end.
    pub(super) other: String,
}

/// What a link holds of the quests asked over it.
#[derive(Clone)]
pub(super) struct Answering;

impl Answering {
    /// A link that has answered nothing yet.
    pub(super) const fn new() -> Self {
        Self
    }

    /// Refuses `asked` through `reply`, whatever `hands` holds.
    pub(super) fn answer(
        &self,
        hands: Result<(PathBuf, Places), String>,
        between: Between,
        asked: Asked,
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        let _ = (self, hands, asked.quest, asked.document, asked.by);
        reply(Err(format!(
            "{} answers {} no quest yet",
            between.here, between.other
        )));
    }
}

/// Whether the end `other` reaches the quest `quest` by this machine's
/// marks in `places`: none yet.
pub(super) fn reaches(places: &Places, other: &str, quest: &str) -> bool {
    let _ = (places, other, quest);
    false
}

#[cfg(test)]
mod tests;
