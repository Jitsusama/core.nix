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
    /// What a seat that asked its node to share a quest is told where
    /// that node was started before it took such an ask and answered
    /// `why`: that nothing is shared, the build that node wants, and
    /// who to tell of it, since a seat starts no node. The word the
    /// seat asked with is said back nowhere: nothing has judged it.
    #[must_use]
    pub fn untaken(why: &str) -> String {
        format!(
            "the node here was started before it took a seat's share of a quest through its \
             worker socket, so nothing is shared, and no ask of a seat's shares a quest here \
             until this room's node runs a build that does. Starting it on one isn't the \
             person's to do by hand: tell your orchestrator, as a finding, that this room's \
             node runs a build from before a seat's share of a quest ({why})",
            why = crate::sprout::said_back(why)
        )
    }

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
                 a seat's ask makes it no more, and only a share of it by name asked as the \
                 node's own account makes it whole, which isn't the person's to do by hand: \
                 where it is wanted whole, tell your orchestrator, as a finding, that \
                 {quest} is shared on this room only as a quest above another; {}",
                holds(*held)
            ),
        }
    }
}
