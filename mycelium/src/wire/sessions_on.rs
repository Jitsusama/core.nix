//! A machine's own sessions as its node says them to another
//! machine's node, and the ask a node takes for them.
//!
//! A node is told other machines' sessions cut to what routing
//! reads, so what decides whether a session may be moved off its
//! machine is whole on that machine alone: whether a terminal is
//! joined to it, when the person last spoke to it, what it has
//! standing to them, the to-dos it holds and what it says of a
//! carry asked of it. Its
//! own node says those, a record a session in the names the list of
//! sessions says them by, and none of a session's words: each value
//! is an id, an address, a machine's name, a kind's word, a boolean
//! or an instant the node spells itself.

use serde::{Deserialize, Serialize};

use crate::record::State;

/// An ask of a node for the sessions of the machine it names, as
/// that machine's own node says them ([`SessionOn`]): the node asks
/// the machine over the link that reaches it now, dialling none,
/// one ask of a machine at a time, and passes on what came back
/// whole or not at all, or says why not in words that open with the
/// machine's name. Named its own machine, the node answers of its
/// own sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionsOn {
    /// The machine asked, by its name.
    pub machine: String,
}

impl SessionsOn {
    /// The most sessions one answer says.
    pub const MOST: usize = 512;

    /// The longest word of an answer, in bytes: an id, an address, a
    /// machine's name, a quest's id, a kind or an instant.
    pub const WORD_MOST: usize = 128;

    /// The most addresses a record says of one session.
    pub const ADDRESSES_MOST: usize = 16;

    /// The most a record lists as standing to the person, and the
    /// most to-dos it lists; a longer list is said as one that
    /// can't be read.
    pub const WANTING_MOST: usize = 64;
}

/// The word said in place of what a presence says in a shape no
/// reader takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoShape {
    /// It says something there, and nothing reads it.
    Unread,
}

/// What a presence says under a key, or that it says something
/// there that no reader takes: `"unread"`. A key left out says the
/// presence says nothing there, so whoever judges by it tells the
/// two apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OrUnread<T> {
    /// It can't be read.
    Unread(NoShape),
    /// What it says.
    As(T),
}

impl<T> OrUnread<T> {
    /// That it says something no reader takes.
    pub const UNREAD: Self = Self::Unread(NoShape::Unread);
}

/// One thing a session has standing, as an entry of its presence's
/// `wanting` says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wanting {
    /// Its kind, where the entry says one in a word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Whether it stands to the person.
    #[serde(
        rename = "forPerson",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub for_person: bool,
}

/// One to-do a session holds for its quest, as an entry of its
/// presence's `toDos` says it, without what is to be done or why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToDo {
    /// The quest it waits for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// Its name within that quest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// How it will be known done, in its kind's word, as `person`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<String>,
}

impl ToDo {
    fn shaped(&self) -> bool {
        [&self.quest, &self.id, &self.done]
            .into_iter()
            .flatten()
            .all(|word| worded(word))
    }
}

/// The one thing a session waits on its person for, without what it
/// asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wants {
    /// Its kind, where it says one in a word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Since when, where it names an instant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
}

/// How a carry asked of a session stands, as the session says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CarryStands {
    /// It took the order and waits on a run or a hold.
    Waiting,
    /// Its work is being carried.
    Carrying,
    /// It refused; why is in its own presence, on its own machine.
    Refused,
}

/// A carry asked of a session, as its presence says it, without
/// the words of a refusal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarrySaid {
    /// The machine it would go to.
    pub to: String,
    /// When it was ordered.
    pub at: String,
    /// How it stands.
    pub state: CarryStands,
    /// Since when it stands so.
    pub since: String,
}

/// What a session's presence says of it, cut to what says whether
/// it may be moved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceOn {
    /// The addresses it goes by, [`SessionsOn::ADDRESSES_MOST`] at
    /// most.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<String>,
    /// How it says it stands, in its own kind's word, as `parked`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Whether it is in a turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<bool>,
    /// Whether the person drives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driven: Option<bool>,
    /// When the park it stood in ended, as its node set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// When the person last spoke to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoken_at: Option<OrUnread<String>>,
    /// What it lists as standing, each by its kind and whether it
    /// stands to the person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wanting: Option<OrUnread<Vec<Wanting>>>,
    /// The one thing it wants of its person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wants: Option<OrUnread<Wants>>,
    /// The to-dos it holds, each by its quest, its name and how it
    /// will be known done.
    #[serde(rename = "toDos", default, skip_serializing_if = "Option::is_none")]
    pub to_dos: Option<OrUnread<Vec<ToDo>>>,
    /// What it says of a carry asked of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carry: Option<CarrySaid>,
}

/// A session as its own machine's node says it to another
/// machine's node, in the names the list of sessions says it by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionOn {
    /// Its id.
    pub id: String,
    /// Its address.
    pub address: String,
    /// The machine it is on: the one asked, under the name the ask
    /// named it by.
    pub machine: String,
    /// The quest it works on, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// How it stands.
    pub state: State,
    /// That its node lists a window a terminal joined it in; left
    /// out where it lists none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub window: bool,
    /// What its record says it waits on its person for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wants: Option<Wants>,
    /// What its presence says, where its node holds one that reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence: Option<PresenceOn>,
}

/// Whether `word` is one a node says here: something, within
/// [`SessionsOn::WORD_MOST`], with nothing in it that a log line
/// would escape.
#[must_use]
pub fn worded(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= SessionsOn::WORD_MOST
        && !word.chars().any(crate::declared::escaped)
}

/// The instant `said` names, as a node spells one, or nothing where
/// it names none.
#[must_use]
pub fn instant(said: &str) -> Option<String> {
    Some(said.parse::<jiff::Timestamp>().ok()?.to_string())
}

/// Whether `said` is an instant as a node spells one.
fn timed(said: &str) -> bool {
    instant(said).is_some_and(|spelled| spelled == said)
}

impl Wants {
    fn shaped(&self) -> bool {
        self.kind.iter().all(|kind| worded(kind)) && self.since.iter().all(|since| timed(since))
    }
}

impl PresenceOn {
    fn shaped(&self) -> bool {
        let spoken = match &self.spoken_at {
            Some(OrUnread::As(at)) => timed(at),
            Some(OrUnread::Unread(_)) | None => true,
        };
        let wanting = match &self.wanting {
            Some(OrUnread::As(listed)) => {
                listed.len() <= SessionsOn::WANTING_MOST
                    && (listed.iter()).all(|one| one.kind.iter().all(|kind| worded(kind)))
            }
            Some(OrUnread::Unread(_)) | None => true,
        };
        let wants = match &self.wants {
            Some(OrUnread::As(wants)) => wants.shaped(),
            Some(OrUnread::Unread(_)) | None => true,
        };
        let to_dos = match &self.to_dos {
            Some(OrUnread::As(listed)) => {
                listed.len() <= SessionsOn::WANTING_MOST && listed.iter().all(ToDo::shaped)
            }
            Some(OrUnread::Unread(_)) | None => true,
        };
        let carry = (self.carry.iter())
            .all(|carry| worded(&carry.to) && timed(&carry.at) && timed(&carry.since));
        self.addresses.len() <= SessionsOn::ADDRESSES_MOST
            && self.addresses.iter().all(|address| worded(address))
            && self.state.iter().all(|state| worded(state))
            && self.ended.iter().all(|ended| timed(ended))
            && spoken
            && wanting
            && wants
            && to_dos
            && carry
    }
}

/// The word a node says in the list's place where a build on the
/// way to the machine is from before the ask, so that machine's
/// node was asked nothing and said nothing of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unasked {
    /// The machine's node, its end of the link, or the link that
    /// reaches it from the node asked, is from before the ask.
    Older,
}

/// What a node answers an ask of a machine's own sessions: each of
/// them, or `"older"` in the list's place, which whoever asked reads
/// apart from a refusal, by the answer's shape and none of its
/// words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OwnSessions {
    /// None is said, and why is the one word.
    Unasked(Unasked),
    /// Each session of the machine's own.
    Said(Vec<SessionOn>),
}

impl OwnSessions {
    /// That a build on the way to the machine is from before the ask.
    pub const OLDER: Self = Self::Unasked(Unasked::Older);
}

impl SessionOn {
    /// Whether each word of it is shaped as a node says it: what
    /// the node that asked holds another machine's answer to before
    /// it passes any of it on, and what a node holds its own to
    /// before it says it.
    #[must_use]
    pub fn shaped(&self) -> bool {
        worded(&self.id)
            && worded(&self.address)
            && worded(&self.machine)
            && self.quest.iter().all(|quest| worded(quest))
            && self.wants.iter().all(Wants::shaped)
            && self.presence.iter().all(PresenceOn::shaped)
    }
}
