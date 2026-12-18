//! A model call one machine lends another: the borrower's pi asks as it
//! would ask a model's relay, and the lender makes the call with its own
//! credentials, which never leave it, answering as the model does. Each
//! crosses the link both machines' nodes already share.
//!
//! [`serve`] is the borrower's side, where pi's requests come in, and
//! [`lender`] the lender's, where they are carried to its model relay.
//!
//! A lender may instead hand a machine it made a budget of its own, key
//! and all, as [`Hands`], so that machine lends its own sessions' calls
//! straight to its upstream rather than across the link: each call then
//! goes up from the machine that made it, not through the lender's.
//!
//! Beside a budget, a lender feeds each worker it made the tokens its
//! feeds file names ([`Fed`], [`lender::feeds`]), such as a forge's token
//! the worker's git reads, which the worker's node writes where its
//! image reads them.

pub mod forge;
pub mod lender;
pub mod serve;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

/// How many [`Lent`]s wait between a lend and its reader at most, at each
/// step from the lender to whoever asked for it.
pub const BACKLOG: usize = 4;

/// A budget a lender hands a machine it made, to lend its own sessions
/// from: a lend file's shape, naming that machine alone and one budget,
/// with no key command in it, and the key that command printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hands {
    /// What may be lent, as a lend file says it: read as the object
    /// its lender wrote ([`crate::heard::word`]), so a map of the name
    /// the library keeps for a word's text is that map, and never
    /// whatever lend the text under it would read as.
    #[serde(deserialize_with = "crate::heard::word")]
    pub lend: serde_json::Value,
    /// The header's value its budget's requests carry.
    pub key: Key,
    /// The tokens fed with it, said only to a worker, and to it whether
    /// or not it is handed a budget. An older end reads none and drops
    /// them unsaid.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feeds: Vec<Fed>,
    /// The machines its lender would feed, said to a worker beside
    /// the tokens fed it, so it passes those tokens on to a machine
    /// beside it only where its lender would feed that machine
    /// ([`lender::WouldFeed`]). It is read apart from the hand, so one
    /// that can't be read passes nothing on and leaves the hand as it
    /// is; an older lender says none, and then nothing is passed on.
    #[serde(
        default,
        deserialize_with = "would_feed_said",
        skip_serializing_if = "Option::is_none"
    )]
    pub would_feed: Option<serde_json::Value>,
}

/// What a hand says of the machines its lender would feed, read as
/// the word it was written as ([`crate::heard::word`]), so one of any
/// shape costs the hand nothing; none where it says nothing.
fn would_feed_said<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    crate::heard::word(said).map(|word| (!word.is_null()).then_some(word))
}

/// The key of a hand's lend that says a machine beside passed it on
/// ([`Hands::passed_on`]).
pub const PASSED_ON: &str = "passed_on";

/// A token fed to a worker beside its lend, standing until its own `exp`
/// says: never in a log, an error or a debug line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fed {
    /// What it is fed as, the name of the file the worker writes it to.
    pub name: String,
    /// The token itself.
    pub token: Key,
    /// When it runs out, in whole seconds since the epoch.
    pub until: i64,
}

impl Hands {
    /// What a lender hands a machine it no longer hands a budget, as a
    /// cut or its lend file says: a lend naming nothing, and no key, which
    /// replaces what it was handed before whole.
    #[must_use]
    pub fn taken_back() -> Self {
        Self {
            lend: serde_json::json!({"vms": [], "budgets": {}}),
            key: Key(String::new()),
            feeds: Vec::new(),
            would_feed: None,
        }
    }

    /// Whether this takes back what was handed before, naming no machine.
    #[must_use]
    pub fn is_taken_back(&self) -> bool {
        self.lend["vms"].as_array().is_some_and(Vec::is_empty)
    }

    /// What a worker passes on to a machine beside it: the tokens its
    /// own lender fed it, `feeds`, each as it was fed, and no lend. The
    /// lend names nothing, so an end from before this reads it as a
    /// take-back from a machine it doesn't borrow from and lets it
    /// pass, and it bears [`PASSED_ON`], which the end that takes it
    /// sets by what its own link proved and never by this word.
    #[must_use]
    pub fn passed_on(feeds: Vec<Fed>) -> Self {
        let mut hands = Self::taken_back();
        hands.lend[PASSED_ON] = serde_json::Value::Bool(true);
        hands.feeds = feeds;
        hands
    }

    /// Whether this is what a machine beside this one passed on
    /// ([`Self::passed_on`]): a lend naming nothing that bears the
    /// mark, with a token at the least.
    #[must_use]
    pub fn is_passed_on(&self) -> bool {
        self.is_taken_back() && self.lend[PASSED_ON] == true && !self.feeds.is_empty()
    }

    /// This with the mark of a machine beside taken off or left, as
    /// `proved` says: the end of a link sets it by whether its other
    /// end is a machine beside this one that something proved, so the
    /// node reads the link's judgement and never the far end's word.
    #[must_use]
    pub fn marked_passed_on(mut self, proved: bool) -> Self {
        if let Some(lend) = self.lend.as_object_mut()
            && !proved
        {
            lend.remove(PASSED_ON);
        }
        self
    }
}

/// A key, which says itself on the wire alone: never in a log, an error
/// or a debug line.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Key(pub String);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(..)")
    }
}

/// A model call asked of the machine lending, as pi asked it, with none
/// of pi's credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lend {
    /// The budget the lender counts it against, where it keeps more than
    /// one; none for its default.
    pub budget: Option<String>,
    /// Its HTTP method.
    pub method: String,
    /// Its path, as pi asked it, such as `/apis/anthropic/v1/messages`.
    pub path: String,
    /// The headers a model's answer turns on, and no others.
    pub headers: Vec<(String, String)>,
    /// Its body, in base64.
    pub body: String,
}

/// A piece of what a lend answers, in the order the lender says them: a
/// head, then its body's pieces, then that it is done; or, before any
/// head, that it is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lent {
    /// The answer's status and headers.
    Head {
        /// Its HTTP status.
        status: u16,
        /// Its headers, as the model gave them.
        headers: Vec<(String, String)>,
    },
    /// A piece of the answer's body, in base64.
    Body(String),
    /// The answer ended whole.
    Done,
    /// The lend was refused, or failed before its head.
    Refused {
        /// The HTTP status pi is answered with: 429 past the day's count,
        /// 403 for a machine cut off or a scope it may not ask, 502 where
        /// the model failed, 503 where no link reaches the lender.
        status: u16,
        /// Why, in words pi shows.
        why: String,
    },
}

impl Lent {
    /// Whether nothing follows it.
    #[must_use]
    pub fn ends(&self) -> bool {
        matches!(self, Self::Done | Self::Refused { .. })
    }
}
