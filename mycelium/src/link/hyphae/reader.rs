//! Where the session that asks for a quest runs on the asking end's
//! machine, as it crosses with the ask: from that machine's node to
//! the link it hands the ask, and over the link as the words of
//! [`Frame::Hypha`].
//!
//! The hold is that node's own reading and never a word the session
//! says: the one the kernel's name for the asking process runs in.
//! The session is the one the node lists as held there, by the id
//! that session said of itself: the node proved the hold it is
//! listed in, and not the id.
//! A session that runs in no hold there, as a conversation a pi host
//! runs does, is said by its id alone where that node proved it the
//! one that asks, by its own process or by the spawner its host said
//! for it, and never by a name the asker gave.
//! An end from before these words sends none and drops any it is
//! sent, so each reads the other as it did before them.
//!
//! [`Frame::Hypha`]: crate::link::Frame::Hypha

use serde::{Deserialize, Serialize};

use crate::link::starts::Asked;

/// What a machine says of a quest it answers no document of to a
/// session its book reads as one here: the words by which the asking
/// end's node knows that machine has none to give, and asks the
/// machines beside it.
pub const NONE_HELD: &str = "it holds none of it, or the hypha keeps its documents home";

/// Where a session that asks for a quest runs on its machine.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reader {
    /// The hold its process runs in. None where the asker runs in
    /// no hold, or its end is from before the word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// The hold that one grew below, where its node says one: no
    /// worker's node does yet, and an end that hears one judges by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<String>,
    /// The session its node lists as held there: of `below` where
    /// that is said, and else of `held`. None where the node lists
    /// none there, or more than one. Where no hold is said, the
    /// session its node proved asks, which runs in none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

impl Reader {
    /// The hold the session is judged by: the one its own grew
    /// below where one is said, and else its own; none where
    /// neither is said.
    #[must_use]
    pub fn hold(&self) -> Option<&str> {
        self.below.as_deref().or(self.held.as_deref())
    }

    /// Whether it says a session for the answering machine's book
    /// to judge: one in a hold, or one its node proved asks that
    /// runs in none. An ask that says neither is judged by what
    /// its machine was given alone.
    #[must_use]
    pub fn judged(&self) -> bool {
        self.hold().is_some() || self.session.is_some()
    }
}

/// Who a quest is asked for.
#[derive(Debug, Clone, Copy)]
pub struct AskedFor<'asked> {
    /// The asker, in the asking node's words, which the answering
    /// end's log says and nothing weighs.
    pub by: &'asked str,
    /// Where its session runs, where its node says a hold or a
    /// session it proved.
    pub reader: Option<&'asked Reader>,
}

impl<'asked> From<&'asked str> for AskedFor<'asked> {
    fn from(by: &'asked str) -> Self {
        Self { by, reader: None }
    }
}

impl Asked {
    /// The ask for `quest`, and its `document` where one is named,
    /// for `asked_for`.
    pub(in crate::link) fn hypha(
        quest: &str,
        document: Option<&str>,
        asked_for: AskedFor<'_>,
    ) -> Self {
        Self::Hypha {
            quest: quest.to_owned(),
            document: document.map(str::to_owned),
            by: asked_for.by.to_owned(),
            reader: asked_for.reader.cloned().unwrap_or_default(),
        }
    }
}

/// A quest's ask as a node hands it to a link another machine
/// dialled, across the node's socket.
#[derive(Debug, Serialize, Deserialize)]
pub(in crate::link) struct QuestAsk {
    quest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    document: Option<String>,
    by: String,
    #[serde(flatten)]
    reader: Reader,
}

impl QuestAsk {
    /// The ask for `quest` and `document`, for `by`, who runs where
    /// `reader` says.
    pub(in crate::link) const fn of(
        quest: String,
        document: Option<String>,
        by: String,
        reader: Reader,
    ) -> Self {
        Self {
            quest,
            document,
            by,
            reader,
        }
    }
}

impl From<QuestAsk> for Asked {
    fn from(asked: QuestAsk) -> Self {
        let QuestAsk {
            quest,
            document,
            by,
            reader,
        } = asked;
        Self::Hypha {
            quest,
            document,
            by,
            reader,
        }
    }
}
