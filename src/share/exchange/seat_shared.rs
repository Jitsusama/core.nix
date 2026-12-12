//! How a quest stands once a seat of its room asked the room's node
//! to share it, and what that seat is told of it.

use super::MOST_BEGUN;

/// How a quest stands once a seat of this room asked its node to
/// share it ([`Places::offer_for_a_seat`]).
///
/// [`Places::offer_for_a_seat`]: super::Places::offer_for_a_seat
#[derive(Debug)]
pub enum SeatShared {
    /// Shared by this ask, with what its share says it goes with.
    Now(String),
    /// Shared here before the ask, and so left as it was: whether
    /// only as a quest above another, and how many of its files the
    /// machine that made this room has said it holds or was seen to
    /// take, none where it has said nothing of it.
    Already {
        /// Whether it is shared only as a quest above another.
        above: bool,
        /// How many of its files that machine said it holds or was
        /// seen to take, not counting one both hold deleted.
        held: Option<usize>,
    },
}

impl SeatShared {
    /// What the seat that asked is told of `quest`, where `maker`
    /// made this room: never that that machine holds it, which this
    /// one can't know, nor that every link carries it.
    #[must_use]
    pub fn said(&self, quest: &str, maker: &str) -> String {
        let made = format!("{maker}, the machine that made this room,");
        let holds = |held: Option<usize>| match held {
            Some(files) => {
                format!("{made} has said it holds, or was seen to take, {files} of its files")
            }
            None => format!("{made} has said nothing of it yet"),
        };
        match self {
            Self::Now(with) => format!(
                "{quest} is shared here, with {with}; {made} takes it up at its next look \
                 where it holds no quest of that id and fewer than {MOST_BEGUN} quests this \
                 room began stand there"
            ),
            Self::Already { above: false, held } => format!(
                "{quest} is shared here already, so nothing changes; {}",
                holds(*held)
            ),
            Self::Already { above: true, held } => format!(
                "{quest} is shared here already as a quest above another, its README alone; \
                 a seat's ask makes it no more, and `mycelium share {quest}` asked by the \
                 node's account makes it whole; {}",
                holds(*held)
            ),
        }
    }
}
