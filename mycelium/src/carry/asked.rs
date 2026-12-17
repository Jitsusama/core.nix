//! Who asks for a carry: how a command line says it, and what each
//! asker has a session told.
//!
//! Apart from the carry's steps, so the words a line of the command
//! is read by and the steer they become stand in one place: a word
//! the person alone may say, as that a quest's sessions go though
//! nothing shows them to be the realm's work, is said to the node
//! by that steer and by nothing else a carry does. And what a
//! program's asking says of how long its order stands.

use std::io;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::ordered;

/// What a program's asking of a carry says of its order: how many
/// seconds it stands through its session's refusal, from its
/// telling, or that the order asked before is taken back. One that
/// says neither is spent by a refusal. An end of a link or a node
/// from before this drops both words, so a taking back is said
/// with no reason, which such a node refuses a carry for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    /// How many seconds the order stands, one to [`Self::MOST`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stands: Option<u64>,
    /// Whether it takes the order back, which none that stands says.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withdrawn: bool,
}

impl Standing {
    /// The most seconds an order stands: the hour a session holds one
    /// to at the most, whatever time it names.
    pub const MOST: u64 = 60 * 60;

    /// An order taken back.
    pub const WITHDRAWN: Self = Self {
        stands: None,
        withdrawn: true,
    };

    /// What a `carry` asked over the daemon interface says of it, as
    /// `stands`: a whole number, and anything else is passed over.
    #[must_use]
    pub fn said(ask: &Value) -> Self {
        Self {
            stands: ask.get("stands").and_then(Value::as_u64),
            withdrawn: false,
        }
    }

    /// Why `machine` takes no order that says this, if it takes
    /// none: one that stands for no second, for more than
    /// [`Self::MOST`], or that is taken back as well.
    #[must_use]
    pub fn refused(&self, machine: &str) -> Option<String> {
        let most = Self::MOST;
        match self.stands? {
            _ if self.withdrawn => Some(format!(
                "{machine} takes an order as one that stands or one taken back, and this \
                 says both: ask with `--stands` or `--withdrawn` alone"
            )),
            0 => Some(format!(
                "{machine} lets an order stand a second at least, and 0 is fewer: ask with \
                 `--stands 1` or more"
            )),
            stands if stands > most => Some(format!(
                "{machine} lets an order stand an hour at most, and {stands} seconds is \
                 more: ask with `--stands {most}` or fewer"
            )),
            _ => None,
        }
    }
}

/// Why no order of the carry of the session going by `address` is
/// told it: a steer whose act is [`ordered::ACT`] is the line a node
/// writes into an inbox itself, and none a session, the person or a
/// link's end says to it.
#[must_use]
pub fn by_no_order(address: &str) -> String {
    format!(
        "a session carries only itself, so {address} is carried at no other session's \
         order: tell it to carry itself"
    )
}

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
