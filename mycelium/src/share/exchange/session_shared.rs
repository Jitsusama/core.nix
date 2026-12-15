//! How a quest stands once a session of its worker asked the worker's node
//! to share it, and what that session is told of it.

use serde::Serialize;

use super::MOST_BEGUN;

/// How a quest stands once a session of this worker asked its node to
/// share it ([`Places::offer_for_a_session`]).
///
/// [`Places::offer_for_a_session`]: super::Places::offer_for_a_session
#[derive(Debug)]
pub enum SessionShared {
    /// Shared by this ask, with what its share says it goes with.
    Now(String),
    /// Shared here before the ask, and so left as it was: whether
    /// only as a quest above another, and how many of its files the
    /// machine that made this worker has said it holds or was seen to
    /// take, none where it has said nothing of it.
    Already {
        /// Whether it is shared only as a quest above another.
        above: bool,
        /// How many of its files that machine said it holds or was
        /// seen to take, not counting one both hold deleted.
        held: Option<usize>,
    },
}

/// How a quest stood as a session asked its node to share it, as the
/// one word the node's answer says beside its sentence, for a
/// program to read: a closed set, each said in lower case. It says
/// nothing of an earlier ask: a quest an ask shared and then failed
/// before its answer is `Already` to the next. A word is added here
/// only with the page saying it, and a reader that meets one it
/// doesn't know reads the sentence, so the sentence beside any word
/// keeps the letters ` is shared here`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    /// Shared by this ask.
    Now,
    /// Shared here before the ask in its own right, and left as it
    /// was.
    Already,
    /// Shared here before the ask only as a quest above another, its
    /// README alone, and left so.
    Above,
}

impl SessionShared {
    /// How the quest stood, in the word a program reads.
    #[must_use]
    pub const fn how(&self) -> How {
        match self {
            Self::Now(_) => How::Now,
            Self::Already { above: false, .. } => How::Already,
            Self::Already { above: true, .. } => How::Above,
        }
    }

    /// What a session that asked its node to share a quest is told where
    /// that node was started before it took such an ask and answered
    /// `why`: that nothing is shared, the build that node wants, and
    /// who to tell of it, since a session starts no node. The word the
    /// session asked with is said back nowhere: nothing has judged it.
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

    /// What the session that asked is told of `quest`, where `maker`
    /// made this worker: never that that machine holds it, which this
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
