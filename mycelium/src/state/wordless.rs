//! What a node holds of a message apart from its words: who sent it,
//! to whom, when, in answer to what and for what. The ties are folded
//! of every message of the day and what waits is judged of them, and
//! neither reads a word one says, yet a day's messages held whole
//! were 128 MiB of a node, some 2.5 KB each. So a node holds every
//! message it keeps as this, the newest of them whole beside it
//! ([`super::whole`]), and a reader that wants an older one's words
//! is handed them of its file in the store.

use std::borrow::{Borrow, Cow};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use serde_json::Value;

use crate::group::Group;
use crate::record::{Intent, Message};

/// A message without its words: what a node holds of each it keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wordless {
    /// Unique across the realm.
    pub id: String,
    /// When it was sent, in the one form a node holds a time in.
    pub at: String,
    /// Who sent it: a peer's address or a person's name.
    pub from: String,
    /// The groups it went to.
    pub groups: Vec<Group>,
    /// What the sender wants from those who hear it.
    pub intent: Option<Intent>,
    /// The message this one answers.
    pub re: Option<String>,
    /// The message this one replaces.
    pub supersedes: Option<Box<str>>,
    /// That the hold it answers is over on the person's word.
    pub ends_hold: bool,
    /// That it only proposes an answer: the one field a message says
    /// beside its own that what waits reads.
    pub proposes: bool,
}

impl Wordless {
    /// What a node holds of `message`, each word of it held to its
    /// own length.
    #[must_use]
    pub fn of(message: &Message) -> Self {
        Self {
            id: message.id.clone(),
            at: message.at.clone(),
            from: message.from.clone(),
            groups: message.groups.clone(),
            intent: message.intent,
            re: message.re.clone(),
            supersedes: message.supersedes.as_deref().map(Box::from),
            ends_hold: message.ends_hold,
            proposes: message.rest.get("proposes") == Some(&Value::Bool(true)),
        }
    }
}

/// What the ties' fold, what waits and a watch's walk read of a
/// message, whether it is held whole or without its words.
pub trait Sent {
    /// Its id, unique across the realm.
    fn id(&self) -> &str;

    /// When it was sent.
    fn at(&self) -> &str;

    /// Who sent it.
    fn from(&self) -> &str;

    /// The groups it went to.
    fn groups(&self) -> &[Group];

    /// What its sender wants from those who hear it.
    fn intent(&self) -> Option<Intent>;

    /// The message it answers.
    fn re(&self) -> Option<&str>;

    /// That the hold it answers is over on the person's word.
    fn ends_hold(&self) -> bool;

    /// The message as what waits hears it where a day's spans are
    /// made: a question or a hold without its words, which no span
    /// says and every reading of what waits would copy.
    fn unworded(&self) -> Cow<'_, Message>;
}

impl Sent for Message {
    fn id(&self) -> &str {
        &self.id
    }

    fn at(&self) -> &str {
        &self.at
    }

    fn from(&self) -> &str {
        &self.from
    }

    fn groups(&self) -> &[Group] {
        &self.groups
    }

    fn intent(&self) -> Option<Intent> {
        self.intent
    }

    fn re(&self) -> Option<&str> {
        self.re.as_deref()
    }

    fn ends_hold(&self) -> bool {
        self.ends_hold
    }

    fn unworded(&self) -> Cow<'_, Message> {
        if matches!(self.intent, Some(Intent::Question | Intent::Hold)) {
            Cow::Owned(Self {
                text: String::new(),
                ..self.clone()
            })
        } else {
            Cow::Borrowed(self)
        }
    }
}

impl Sent for Wordless {
    fn id(&self) -> &str {
        &self.id
    }

    fn at(&self) -> &str {
        &self.at
    }

    fn from(&self) -> &str {
        &self.from
    }

    fn groups(&self) -> &[Group] {
        &self.groups
    }

    fn intent(&self) -> Option<Intent> {
        self.intent
    }

    fn re(&self) -> Option<&str> {
        self.re.as_deref()
    }

    fn ends_hold(&self) -> bool {
        self.ends_hold
    }

    fn unworded(&self) -> Cow<'_, Message> {
        let proposes = self
            .proposes
            .then(|| ("proposes".to_owned(), Value::Bool(true)));
        Cow::Owned(Message {
            id: self.id.clone(),
            at: self.at.clone(),
            from: self.from.clone(),
            groups: self.groups.clone(),
            intent: self.intent,
            text: String::new(),
            re: self.re.clone(),
            supersedes: self.supersedes.as_deref().map(str::to_owned),
            from_realm: None,
            for_realm: None,
            ends_hold: self.ends_hold,
            pid: None,
            hosted: false,
            invite: None,
            rest: proposes.into_iter().collect(),
        })
    }
}

/// A message a node holds, found among the others by its id alone, so
/// the ids a node knows its messages by are the messages' own and no
/// copy of each.
#[derive(Debug)]
pub(super) struct ById(pub(super) Arc<Wordless>);

impl Borrow<str> for ById {
    fn borrow(&self) -> &str {
        &self.0.id
    }
}

impl Hash for ById {
    fn hash<H: Hasher>(&self, to: &mut H) {
        self.0.id.as_str().hash(to);
    }
}

impl PartialEq for ById {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}

impl Eq for ById {}
