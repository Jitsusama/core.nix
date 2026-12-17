//! Who asks for a carry: how a command line says it, and what each
//! asker has a session told.
//!
//! Apart from the carry's steps, so the words a line of the command
//! is read by and the steer they become stand in one place: a word
//! the person alone may say, as that a quest's sessions go though
//! nothing shows them to be the realm's work, is said to the node
//! by that steer and by nothing else a carry does.

use std::io;

use serde_json::{Value, json};

use super::ordered;

/// Who asks for a carry, which each session told hears it is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked<'a> {
    /// The person, at their own login: `true` where they said its
    /// sessions go though nothing shows them to be the realm's
    /// work, which their node takes from no other asker.
    Person(bool),
    /// The quest's orchestrator, for the reason it gives.
    Ordered(&'a str),
    /// The session going by the id `session`, for the reason `why`: only
    /// that session goes, the quest's others staying where they run.
    Itself {
        /// The session's id, as its own pi names it.
        session: &'a str,
        /// Why it carries itself.
        why: &'a str,
    },
}

impl<'a> Asked<'a> {
    /// Who asks the carry a command line says: the person where it
    /// gives no reason, saying `though` where the line did; the
    /// quest's orchestrator for the reason `why`; and where the line
    /// says `itself` too, the session `session`, as its own pi names
    /// it.
    ///
    /// # Errors
    ///
    /// Where a session is to carry itself and no pi named it.
    pub fn said(
        (why, itself, though): (Option<&'a str>, bool, bool),
        session: Option<&'a str>,
    ) -> io::Result<Self> {
        let unnamed = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "a session carries itself from its own pi, which names it in PI_SESSION_ID",
            )
        };
        Ok(match (why, itself) {
            (None, _) => Self::Person(though),
            (Some(why), false) => Self::Ordered(why),
            (Some(why), true) => Self::Itself {
                session: session.ok_or_else(unnamed)?,
                why,
            },
        })
    }

    /// The reason it was asked for, where one is given.
    pub(super) fn why(&self) -> Option<&str> {
        match self {
            Self::Person(_) => None,
            Self::Ordered(why) | Self::Itself { why, .. } => Some(why),
        }
    }

    /// The steer each session it carries to `to` is told. The
    /// person's word that it goes though unshown is said only where
    /// they gave it, as `though_unshown`, so a carry without it is
    /// told as it always was.
    pub(super) fn steer(&self, to: &str) -> Value {
        match *self {
            Self::Person(false) => json!({"act": "carry", "to": to, "from": "person"}),
            Self::Person(true) => {
                json!({"act": "carry", "to": to, "from": "person", "though_unshown": true})
            }
            Self::Ordered(why) => json!({"act": ordered::ACT, "to": to, "why": why}),
            Self::Itself { why, .. } => json!({"act": ordered::ITSELF, "to": to, "why": why}),
        }
    }
}
